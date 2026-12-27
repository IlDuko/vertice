//! Ventana sin activación. Windows conserva el último mapa de bits hasta el
//! próximo cambio. El procedimiento de ventana no guarda punteros a Rust.
use crate::placement::{Bounds, Display};
use resvg::tiny_skia::Pixmap;
use std::{mem::size_of, ptr};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, PCWSTR, Result, w},
};

// El diálogo de archivos y el menú de bandeja ejecutan su propio bucle.
// El procedimiento de la ventana puede retirar la mira de inmediato sin
// esperar a que termine ese bucle ni acceder al estado Rust de Desktop.
thread_local! {
    static ACTIVE_OVERLAY: std::cell::Cell<HWND> = const { std::cell::Cell::new(HWND(std::ptr::null_mut())) };
}

pub(super) fn hide_immediately() {
    let hwnd = ACTIVE_OVERLAY.get();
    if !hwnd.is_invalid() {
        // Mismo hilo que show y Drop. El handle se invalida antes de destruirlo.
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

impl From<RECT> for Bounds {
    fn from(r: RECT) -> Self {
        Self {
            left: r.left,
            top: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
        }
    }
}

pub fn monitors() -> Vec<Display> {
    unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, param: LPARAM) -> BOOL {
        // EnumDisplayMonitors invoca esta función de forma síncrona. param apunta
        // al Vec exclusivo de monitors y MONITORINFOEXW empieza por MONITORINFO.
        unsafe {
            let list = &mut *(param.0 as *mut Vec<Display>);
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(h, &mut info.monitorInfo).as_bool() {
                let mut x = 96;
                let mut y = 96;
                let _ = GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
                let mut mode = DEVMODEW {
                    dmSize: size_of::<DEVMODEW>() as u16,
                    ..Default::default()
                };
                let name = PCWSTR(info.szDevice.as_ptr());
                let _ = EnumDisplaySettingsW(name, ENUM_CURRENT_SETTINGS, &mut mode);
                list.push(Display {
                    name: name.to_string().unwrap_or_default(),
                    area: info.monitorInfo.rcMonitor.into(),
                    primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                    dpi: x,
                    hz: mode.dmDisplayFrequency,
                });
            }
        }
        true.into()
    }
    let mut result = Vec::<Display>::new();
    // Sin referencias al vector fuera de la llamada síncrona.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(ptr::from_mut(&mut result) as isize),
        );
    }
    result.sort_by_key(|d| !d.primary);
    result
}

pub fn foreground_bounds() -> Option<Bounds> {
    // GetClientRect y ClientToScreen validan el HWND, que puede haber caducado.
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || IsIconic(h).as_bool() {
            return None;
        }
        let mut r = RECT::default();
        let mut pt = POINT::default();
        GetClientRect(h, &mut r).ok()?;
        if !ClientToScreen(h, &mut pt).as_bool() {
            return None;
        }
        (r.right > 0 && r.bottom > 0).then_some(Bounds {
            left: pt.x,
            top: pt.y,
            width: r.right,
            height: r.bottom,
        })
    }
}

unsafe extern "system" fn transparent_window(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // Los argumentos no procesados pertenecen al mensaje Win32 original.
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

struct Dib {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    size: SIZE,
}
impl Dib {
    fn new(width: i32, height: i32) -> Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        // Imagen BGRA de arriba abajo. El DC y la selección pertenecen sólo
        // a este hilo. Revertimos cada recurso adquirido si falla otro.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            let mut bits = ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            {
                Ok(b) => b,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, bitmap.into());
            if old.is_invalid() || bits.is_null() {
                let e = windows::core::Error::from_thread();
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(dc);
                return Err(e);
            }
            Ok(Self {
                dc,
                bitmap,
                old,
                bits: bits.cast(),
                size: SIZE {
                    cx: width,
                    cy: height,
                },
            })
        }
    }
    fn upload(&mut self, source: &Pixmap) {
        let len = self.size.cx as usize * self.size.cy as usize * 4;
        assert_eq!(len, source.data().len());
        // El DIB seleccionado tiene exactamente len bytes. El acceso es exclusivo
        // y termina antes de que UpdateLayeredWindow lea la memoria.
        let output = unsafe { std::slice::from_raw_parts_mut(self.bits, len) };
        for (dst, src) in output
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(source.data().as_chunks::<4>().0)
        {
            dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
        }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        // El objeto anterior pertenece a GDI. Sólo destruimos nuestros objetos.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Overlay {
    hwnd: HWND,
    dib: Option<Dib>,
    shown: bool,
}
impl Overlay {
    pub fn create() -> Result<Self> {
        // Clase privada sin estado. Crear dos overlays en pruebas puede
        // encontrar la misma clase registrada en este módulo.
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            let class = w!("Vertice.Transparent.Reticle");
            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class,
                lpfnWndProc: Some(transparent_window),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(windows::core::Error::from_thread());
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW,
                class,
                w!("Vértice • Overlay"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )?;
            Ok(Self {
                hwnd,
                dib: None,
                shown: false,
            })
        }
    }
    pub fn is_visible(&self) -> bool {
        self.shown
    }
    pub fn handle(&self) -> HWND {
        self.hwnd
    }
    pub fn hide(&mut self) {
        if self.shown {
            // La ventana es propiedad del hilo actual y sigue viva.
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.shown = false;
        }
    }
    pub fn show(&mut self, pixmap: &Pixmap, center: (i32, i32)) -> Result<()> {
        let (w, h) = (pixmap.width() as i32, pixmap.height() as i32);
        if self
            .dib
            .as_ref()
            .is_none_or(|d| d.size.cx != w || d.size.cy != h)
        {
            self.dib = Some(Dib::new(w, h)?);
        }
        let d = self.dib.as_mut().unwrap();
        d.upload(pixmap);
        let dest = POINT {
            x: center.0 - w / 2,
            y: center.1 - h / 2,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // Todas las estructuras y el DC viven durante ambas llamadas.
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&dest),
                Some(&d.size),
                Some(d.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
            if !self.shown {
                self.raise()?;
            }
        }
        Ok(())
    }
    pub fn raise(&mut self) -> Result<()> {
        // NOACTIVATE es obligatorio incluso cuando cambia la ventana en primer plano.
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
        }
        ACTIVE_OVERLAY.set(self.hwnd);
        self.shown = true;
        Ok(())
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        if ACTIVE_OVERLAY.get() == self.hwnd {
            ACTIVE_OVERLAY.set(HWND::default());
        }
        // Creada y destruida en el mismo hilo, antes de salir del bucle Win32.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
