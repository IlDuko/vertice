//! Integración con el escritorio del usuario, sin privilegios elevados.
use crate::model::{COMMANDS, Settings, Shortcut, Visibility};
use std::{
    ffi::OsString,
    mem::size_of,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{DataExchange::*, Memory::*, Registry::*, Threading::*},
        UI::{
            Controls::Dialogs::*,
            Input::{KeyboardAndMouse::*, XboxController::*},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::{Error, HSTRING, PCWSTR, PWSTR, w},
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APP: PCWSTR = w!("Vertice");
pub const TRAY: u32 = WM_APP + 1;
pub const RESTORE: u32 = WM_APP + 2;
const UNICODE: u32 = 13;

pub fn checksum(bytes: &[u8]) -> Result<String, String> {
    use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
    let mut digest = [0u8; 32];
    // Pseudohandle de CNG de Windows 10+. Sólo se pasan arreglos de bytes
    // durante la llamada síncrona. El archivo nunca se carga como código.
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut digest) }
        .ok()
        .map_err(|e| e.to_string())?;
    Ok(digest.iter().map(|value| format!("{value:02x}")).collect())
}

fn startup_command() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\" --tray", exe.display()))
}

fn registered_command() -> Result<Option<String>, String> {
    let mut buf = vec![0u16; 32768];
    let mut bytes = (buf.len() * 2) as u32;
    // RegGetValue recibe bytes, el búfer se mantiene vivo durante la lectura de HKCU.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            APP,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    result.ok().map_err(|e| e.to_string())?;
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Ok(Some(String::from_utf16_lossy(&buf[..end])))
}

pub fn startup() -> bool {
    matches!((registered_command(),startup_command()),(Ok(Some(value)),Ok(own)) if value.eq_ignore_ascii_case(&own))
}

pub fn set_startup(enable: bool) -> Result<(), String> {
    // Ruta fija al binario actual entre comillas. La configuración importada
    // no puede indicar ejecutables ni activar esta preferencia.
    let own = startup_command()?;
    if let Some(value) = registered_command()?
        && !value.eq_ignore_ascii_case(&own)
    {
        return Err("Otra copia ya ocupa la entrada de inicio. Desactívala desde esa copia. / Another copy owns this startup entry. Turn it off there first.".into());
    }
    let status = unsafe {
        if enable {
            let cmd = HSTRING::from(own);
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                APP,
                REG_SZ.0,
                Some(cmd.as_ptr().cast()),
                (cmd.len() as u32 + 1) * 2,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, APP)
        }
    };
    if !enable && status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    status.ok().map_err(|e| e.to_string())
}

pub fn open_folder(hwnd: HWND, path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Err("Carpeta / Folder".into());
    }
    // Ruta de datos o carpeta del ejecutable, nunca una ruta leída de un diseño.
    let status = unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("open"),
            &HSTRING::from(path.as_os_str()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if status.0 as isize <= 32 {
        return Err("No se pudo abrir la carpeta / Could not open folder".into());
    }
    Ok(())
}

pub fn file(
    hwnd: HWND,
    save: bool,
    extension: &str,
    filename: &str,
) -> Result<Option<PathBuf>, String> {
    let label = match extension {
        "image" => "PNG, SVG, WebP\0*.png;*.svg;*.webp\0\0",
        "png" => "PNG\0*.png\0\0",
        "svg" => "SVG\0*.svg\0\0",
        "exe" => "Windows (*.exe)\0*.exe\0\0",
        _ => "JSON\0*.json\0\0",
    };
    let filter: Vec<_> = label.encode_utf16().collect();
    let ext = HSTRING::from(extension);
    let mut buf = vec![0_u16; 32768];
    for (unit, c) in buf.iter_mut().zip(filename.encode_utf16()) {
        *unit = c
    }
    let flags = OFN_EXPLORER
        | OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | OFN_DONTADDTORECENT
        | if save {
            OFN_OVERWRITEPROMPT
        } else {
            OFN_FILEMUSTEXIST
        };
    let mut d = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: PCWSTR(ext.as_ptr()),
        Flags: flags,
        ..Default::default()
    };
    // El diálogo es modal. El filtro termina en doble cero y el búfer vive
    // hasta el retorno, incluido el terminador.
    let accepted = unsafe {
        if save {
            GetSaveFileNameW(&mut d)
        } else {
            GetOpenFileNameW(&mut d)
        }
    };
    if !accepted.as_bool() {
        let error = unsafe { CommDlgExtendedError() };
        return if error.0 == 0 {
            Ok(None)
        } else {
            Err(format!("Diálogo / Dialog ({})", error.0))
        };
    }
    let len = buf.iter().position(|&v| v == 0).unwrap_or(buf.len());
    let path = PathBuf::from(OsString::from_wide(&buf[..len]));
    if save
        && !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(extension))
    {
        return Err(format!(
            "Extensión requerida / Required extension .{extension}"
        ));
    }
    Ok(Some(path))
}

struct Clipboard;
impl Clipboard {
    fn open(hwnd: HWND) -> Result<Self, String> {
        // La guarda mantiene abierto el portapapeles durante la operación.
        unsafe { OpenClipboard(Some(hwnd)) }.map_err(|e| e.to_string())?;
        Ok(Self)
    }
}
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}
pub fn copy(hwnd: HWND, text: &str) -> Result<(), String> {
    let data: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let _clip = Clipboard::open(hwnd)?;
    // El bloque es nuestro hasta que SetClipboardData tiene éxito. Windows se
    // convierte entonces en el propietario y lo libera al sustituir el texto.
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2).map_err(|e| e.to_string())?;
        let ptr = GlobalLock(mem).cast::<u16>();
        if ptr.is_null() {
            let e = Error::from_thread();
            let _ = GlobalFree(Some(mem));
            return Err(e.to_string());
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
        let _ = GlobalUnlock(mem);
        if let Err(e) =
            EmptyClipboard().and_then(|_| SetClipboardData(UNICODE, Some(HANDLE(mem.0))))
        {
            let _ = GlobalFree(Some(mem));
            return Err(e.to_string());
        }
    }
    Ok(())
}
pub fn paste(hwnd: HWND) -> Result<String, String> {
    let _clip = Clipboard::open(hwnd)?;
    // Sólo leemos texto UTF-16 dentro del tamaño real del bloque bloqueado.
    unsafe {
        let mem = HGLOBAL(GetClipboardData(UNICODE).map_err(|e| e.to_string())?.0);
        let len = GlobalSize(mem) / 2;
        if len > 9 * 1024 * 1024 {
            return Err("Texto demasiado largo / Text too long".into());
        }
        let p = GlobalLock(mem).cast::<u16>();
        if p.is_null() {
            return Err(Error::from_thread().to_string());
        }
        let data = std::slice::from_raw_parts(p, len);
        let text =
            String::from_utf16_lossy(&data[..data.iter().position(|v| *v == 0).unwrap_or(len)]);
        let _ = GlobalUnlock(mem);
        Ok(text)
    }
}

pub fn foreground_process() -> Option<String> {
    // Sólo se solicita el nombre del ejecutable. El identificador se cierra
    // incluso si el proceso sale mientras se consulta su ruta.
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut id));
        if id == std::process::id() || id == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
        let path = OsString::from_wide(&buf[..len as usize]);
        Some(Path::new(&path).file_name()?.to_string_lossy().into_owned())
    }
}

pub fn matches_input(visibility: Visibility) -> Option<bool> {
    // Lectura puntual sólo si el usuario habilita la condición.
    unsafe {
        match visibility {
            Visibility::Always => Some(true),
            Visibility::HoldRight => Some(GetAsyncKeyState(VK_RBUTTON.0 as i32) < 0),
            Visibility::HideRight => Some(GetAsyncKeyState(VK_RBUTTON.0 as i32) >= 0),
            Visibility::HoldLeftTrigger => {
                let mut state = XINPUT_STATE::default();
                (XInputGetState(0, &mut state) == 0).then_some(state.Gamepad.bLeftTrigger > 30)
            }
        }
    }
}

pub struct Hotkeys {
    hwnd: HWND,
    registered: [bool; COMMANDS],
}
impl Hotkeys {
    pub fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            registered: [false; COMMANDS],
        }
    }
    pub fn bind(&mut self, keys: &[Shortcut; COMMANDS]) -> Vec<usize> {
        self.clear();
        let mut conflicts = Vec::new();
        for (i, key) in keys.iter().enumerate() {
            let mut mods = MOD_NOREPEAT;
            if key.ctrl {
                mods |= MOD_CONTROL
            }
            if key.alt {
                mods |= MOD_ALT
            }
            if key.shift {
                mods |= MOD_SHIFT
            }
            // Los identificadores son locales a nuestra ventana y no se reutilizan
            // hasta desregistrar el mapa anterior.
            let ok = unsafe { RegisterHotKey(Some(self.hwnd), i as i32 + 1, mods, key.key.into()) }
                .is_ok();
            self.registered[i] = ok;
            if !ok {
                conflicts.push(i)
            }
        }
        conflicts
    }
    fn clear(&mut self) {
        for (i, active) in self.registered.iter_mut().enumerate() {
            if *active {
                unsafe {
                    let _ = UnregisterHotKey(Some(self.hwnd), i as i32 + 1);
                }
                *active = false;
            }
        }
    }
}
impl Drop for Hotkeys {
    fn drop(&mut self) {
        self.clear()
    }
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    pub ready: bool,
}
impl Tray {
    pub fn new(hwnd: HWND, icon: HICON) -> Self {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: TRAY,
            hIcon: icon,
            ..Default::default()
        };
        for (dest, c) in data.szTip.iter_mut().zip("Vértice".encode_utf16()) {
            *dest = c
        }
        let mut tray = Self { data, ready: false };
        tray.install();
        tray
    }
    pub fn install(&mut self) {
        // El shell copia los datos. El icono compartido vive con el módulo.
        self.ready = unsafe { Shell_NotifyIconW(NIM_ADD, &self.data) }.as_bool();
    }
    pub fn menu(&self, s: &Settings) -> windows::core::Result<usize> {
        let en = s.prefs.english;
        let label = |es: &str, en_text: &str| HSTRING::from(if en { en_text } else { es });
        // El menú se destruye tanto al seleccionar como al cancelar o fallar.
        unsafe {
            let menu = CreatePopupMenu()?;
            let result = (|| {
                AppendMenuW(menu, MF_STRING, 1, &label("Abrir Vértice", "Open Vértice"))?;
                let toggle = if s.prefs.active {
                    label("Ocultar mira", "Hide reticle")
                } else {
                    label("Activar mira", "Enable reticle")
                };
                AppendMenuW(menu, MF_STRING, 2, &toggle)?;
                AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
                for (i, profile) in s.profiles.iter().enumerate() {
                    let flags = if s.current == i {
                        MF_CHECKED
                    } else {
                        MF_STRING
                    };
                    AppendMenuW(
                        menu,
                        flags,
                        100 + i,
                        &HSTRING::from(profile.name.replace('&', "&&")),
                    )?;
                }
                AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
                AppendMenuW(
                    menu,
                    MF_STRING,
                    3,
                    &label("Desactivar de emergencia", "Emergency off"),
                )?;
                AppendMenuW(menu, MF_STRING, 4, &label("Salir", "Exit"))?;
                let mut p = POINT::default();
                GetCursorPos(&mut p)?;
                let _ = SetForegroundWindow(self.data.hWnd);
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    p.x,
                    p.y,
                    None,
                    self.data.hWnd,
                    None,
                );
                let _ = PostMessageW(Some(self.data.hWnd), WM_NULL, WPARAM(0), LPARAM(0));
                Ok(command.0 as usize)
            })();
            let _ = DestroyMenu(menu);
            result
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        if self.ready {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data);
            }
        }
    }
}
