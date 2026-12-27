use super::{input, shell};
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Accessibility::*, HiDpi::*, WindowsAndMessaging::*},
    },
    core::{Error, HSTRING, PCWSTR, Result, w},
};

const CLASS: PCWSTR = w!("Vertice.ReticleStudio.Main");
const FOCUS: u32 = WM_APP + 3;
const MOVED: u32 = WM_APP + 4;
const BACKGROUND: u32 = WM_APP + 5;
const TO_TRAY: u32 = WM_APP + 6;
thread_local! {
    static QUEUE: RefCell<Vec<Signal>> = const {RefCell::new(Vec::new())};
    static MAIN:Cell<HWND>=const{Cell::new(HWND(std::ptr::null_mut()))};
    static TASKBAR:Cell<u32>=const{Cell::new(0)};
    static CURSOR:Cell<egui::CursorIcon>=const{Cell::new(egui::CursorIcon::Default)};
}

pub enum Signal {
    Paint,
    Minimize,
    Restore,
    Background,
    ToTray,
    Close,
    Display,
    Foreground,
    Moved,
    Taskbar,
    Tray,
    Hotkey(usize),
    Input(u32, usize, isize, egui::Modifiers),
}

pub fn take() -> Vec<Signal> {
    QUEUE.with(|q| q.take())
}
pub fn cursor(icon: egui::CursorIcon) {
    CURSOR.set(icon)
}

unsafe extern "system" fn events(
    _: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    id: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    // WINEVENT_OUTOFCONTEXT entrega el callback en el hilo que instaló el hook.
    // Las ventanas secundarias, caret y objetos de accesibilidad se descartan.
    if id != 0 || child != 0 || h.is_invalid() {
        return;
    }
    let main = MAIN.get();
    if main.is_invalid() {
        return;
    }
    unsafe {
        let msg = if event == EVENT_SYSTEM_FOREGROUND {
            FOCUS
        } else if h == GetForegroundWindow() {
            MOVED
        } else {
            return;
        };
        let _ = PostMessageW(Some(main), msg, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn proc(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // La cola se presta únicamente para push. El código de dibujo y los
    // diálogos se ejecutan fuera de WndProc para admitir mensajes anidados.
    let signal = match m {
        WM_PAINT => {
            unsafe {
                let _ = ValidateRect(Some(hwnd), None);
            }
            Signal::Paint
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_ENDSESSION if w.0 == 0 => return LRESULT(0),
        WM_CLOSE | WM_ENDSESSION => Signal::Close,
        WM_SIZE if w.0 as u32 == SIZE_MINIMIZED => Signal::Minimize,
        WM_SIZE => Signal::Paint,
        WM_GETMINMAXINFO => {
            // El SO proporciona un MINMAXINFO escribible durante este mensaje.
            unsafe {
                let limits = &mut *(l.0 as *mut MINMAXINFO);
                let dpi = GetDpiForWindow(hwnd).max(96) as i32;
                limits.ptMinTrackSize = POINT {
                    x: (760 * dpi / 96).min(960),
                    y: (510 * dpi / 96).min(620),
                };
            }
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            // Se copia el RECT sugerido mientras es válido. SetWindowPos puede
            // despachar un WM_SIZE anidado antes de devolver el control.
            unsafe {
                let r = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            Signal::Display
        }
        WM_DISPLAYCHANGE | WM_POWERBROADCAST | WM_SETTINGCHANGE => Signal::Display,
        WM_HOTKEY if (1..=crate::model::COMMANDS).contains(&w.0) => {
            let id = w.0 - 1;
            if id == 1 || id == 5 {
                super::overlay::hide_immediately();
            }
            Signal::Hotkey(id)
        }
        shell::TRAY => match l.0 as u32 {
            WM_LBUTTONUP => Signal::Restore,
            WM_RBUTTONUP | WM_CONTEXTMENU => Signal::Tray,
            _ => return LRESULT(0),
        },
        shell::RESTORE => Signal::Restore,
        BACKGROUND => Signal::Background,
        TO_TRAY => Signal::ToTray,
        FOCUS => Signal::Foreground,
        MOVED => Signal::Moved,
        WM_SETCURSOR if l.0 as u16 == HTCLIENT as u16 => {
            input::set_cursor(CURSOR.get());
            return LRESULT(1);
        }
        _ if m != 0 && m == TASKBAR.get() => Signal::Taskbar,
        _ if input::INPUT_MESSAGES.contains(&m) => Signal::Input(m, w.0, l.0, input::modifiers()),
        // Reenvío del mensaje nativo, sin alterar sus parámetros.
        _ => return unsafe { DefWindowProcW(hwnd, m, w, l) },
    };
    QUEUE.with(|q| q.borrow_mut().push(signal));
    LRESULT(0)
}

pub struct Instance(HANDLE);
impl Instance {
    pub fn acquire() -> Result<Option<Self>> {
        let has = |flag: &str| std::env::args_os().skip(1).any(|a| a == flag);
        let message = if has("--quit") {
            WM_CLOSE
        } else if has("--tray") {
            TO_TRAY
        } else if has("--no-focus") {
            BACKGROUND
        } else {
            shell::RESTORE
        };
        // El mutex se mantiene durante la sesión. Una segunda invocación sólo
        // solicita una acción de ventana al ejemplar de Vértice existente.
        unsafe {
            let handle = CreateMutexW(None, false, w!("Local\\Vertice.CrosshairStudio.1"))?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                if let Ok(h) = FindWindowW(CLASS, None) {
                    PostMessageW(Some(h), message, WPARAM(0), LPARAM(0))?;
                }
                return Ok(None);
            }
            if message == WM_CLOSE {
                let _ = CloseHandle(handle);
                return Ok(None);
            }
            Ok(Some(Self(handle)))
        }
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub struct Window {
    pub hwnd: HWND,
    pub icon: HICON,
    hooks: Vec<HWINEVENTHOOK>,
}
impl Window {
    pub fn new() -> Result<Self> {
        // La clase y el icono son del módulo principal. La ventana y sus
        // hooks se crean y destruyen en este hilo.
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            // MAKEINTRESOURCEW(1). Win32 interpreta la palabra baja como ID, sin desreferenciarla.
            let icon = LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1)))?;
            let wc = WNDCLASSW {
                hInstance: instance,
                hIcon: icon,
                lpszClassName: CLASS,
                lpfnWndProc: Some(proc),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(Error::from_thread());
            }
            let mut work = RECT::default();
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(std::ptr::from_mut(&mut work).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )?;
            let scale = GetDpiForSystem() as f32 / 96.;
            let width = ((1260. * scale) as i32).min(work.right - work.left);
            let height = ((824. * scale) as i32).min(work.bottom - work.top);
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                CLASS,
                w!("Vértice"),
                WS_OVERLAPPEDWINDOW,
                (work.left + work.right - width) / 2,
                (work.top + work.bottom - height) / 2,
                width,
                height,
                None,
                None,
                Some(instance),
                None,
            )?;
            MAIN.set(hwnd);
            TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            let mut hooks = Vec::new();
            for event in [
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_MOVESIZEEND,
                EVENT_OBJECT_LOCATIONCHANGE,
            ] {
                let hook = SetWinEventHook(
                    event,
                    event,
                    None,
                    Some(events),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                );
                if !hook.is_invalid() {
                    hooks.push(hook)
                }
            }
            Ok(Self { hwnd, icon, hooks })
        }
    }
    pub fn tracking(&self) -> bool {
        self.hooks.len() == 3
    }
    pub fn theme(&self, light: bool) {
        let dark = (!light) as i32;
        // Versiones antiguas pueden ignorar el color de la barra de título.
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                std::ptr::from_ref(&dark).cast(),
                size_of::<i32>() as u32,
            );
        }
    }
    pub fn size(&self) -> (u32, u32) {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rect);
        }
        (rect.right.max(0) as u32, rect.bottom.max(0) as u32)
    }
    pub fn scale(&self) -> f32 {
        unsafe { GetDpiForWindow(self.hwnd) }.max(96) as f32 / 96.
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() && !IsIconic(self.hwnd).as_bool() }
    }
    pub fn show(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
    }
    pub fn show_behind(&self) {
        // Mostrar el editor en segundo plano sin activar ni mover otras ventanas.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
    }
    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn minimize(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        MAIN.set(HWND::default());
        unsafe {
            for h in &self.hooks {
                let _ = UnhookWinEvent(*h);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

pub fn alert(message: &str) {
    // Texto local de error, con almacenamiento válido durante el diálogo.
    unsafe {
        let _ = MessageBoxW(
            None,
            &HSTRING::from(message),
            w!("Vértice"),
            MB_ICONERROR | MB_OK,
        );
    }
}

pub fn pump() -> bool {
    // Límite por lote para que un flujo de eventos no retrase guardado y atajos.
    unsafe {
        let mut msg = MSG::default();
        for _ in 0..128 {
            if !PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                break;
            }
            if msg.message == WM_QUIT {
                return false;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    true
}

pub fn wait(timeout: u32) {
    if QUEUE.with(|q| !q.borrow().is_empty()) {
        return;
    }
    // Sin handles externos. El hilo se duerme hasta la próxima entrada o plazo.
    unsafe {
        let _ = MsgWaitForMultipleObjectsEx(None, timeout, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
    }
}
