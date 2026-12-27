#![cfg(windows)]
//! Pruebas de escritorio optativas. Sólo crean ventanas del proceso de pruebas.
use std::time::{Duration, Instant};
use vertice::{
    model::*,
    native::{
        overlay::{self, Overlay},
        shell::Hotkeys,
        window,
    },
    render::Renderer,
};
use windows::{
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
    core::w,
};

struct Receiver(HWND);
unsafe extern "system" fn receiver_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Reenvía los parámetros del mensaje original.
    unsafe { DefWindowProcW(hwnd, message, w, l) }
}
fn test_center() -> (i32, i32) {
    let area = overlay::monitors()
        .into_iter()
        .next()
        .expect("display")
        .area;
    if std::env::var_os("VERTICE_CLICK_TEST").is_some() {
        (area.left + 110, area.top + 100)
    } else {
        (area.left + 55, area.top + 74)
    }
}
impl Receiver {
    fn new() -> Self {
        // Ventana de prueba, sin depender de aplicaciones abiertas.
        let (x, y) = test_center();
        let interactive = std::env::var_os("VERTICE_CLICK_TEST").is_some();
        let (ex, style, width, height) = if interactive {
            (
                WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                WS_POPUP | WS_BORDER,
                116,
                100,
            )
        } else {
            (
                WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                WS_POPUP,
                64,
                64,
            )
        };
        let hwnd = unsafe {
            let instance = GetModuleHandleW(None).unwrap().into();
            let class = w!("Vertice.Test.Receiver");
            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class,
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpfnWndProc: Some(receiver_proc),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                assert_eq!(GetLastError(), ERROR_CLASS_ALREADY_EXISTS);
            }
            CreateWindowExW(
                ex,
                class,
                w!("Vértice · Prueba de clic"),
                style,
                x - width / 2,
                y - height / 2,
                width,
                height,
                None,
                None,
                Some(instance),
                None,
            )
            .unwrap()
        };
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        Self(hwnd)
    }
}
impl Drop for Receiver {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

#[test]
#[ignore = "Requiere una sesión interactiva de Windows"]
fn overlay_transparent_without_focus() {
    let receiver = Receiver::new();
    let mut overlay = Overlay::create().unwrap();
    let mut renderer = Renderer::default();
    let mut design = Design::new(
        1,
        "Test",
        Category::Custom,
        vec![Layer::new(Shape::Dot, [255, 0, 0, 255], 14., 1.)],
    );
    design.style.outline = 0.;
    let bitmap = renderer.draw(&design, 1., 0., false).unwrap();
    // El destino previo debe ser nuestra ventana. Algunos escritorios tienen
    // zonas reservadas. Sólo se mueve la ventana de prueba y nunca otra app.
    let monitor = overlay::monitors()[0].area;
    let mut candidates = vec![test_center()];
    if std::env::var_os("VERTICE_CLICK_TEST").is_none() {
        for (x, y) in [
            (110, 100),
            (monitor.width - 86, 135),
            (114, monitor.height - 137),
            (monitor.width - 197, monitor.height - 175),
            (monitor.width / 3, 120),
        ] {
            candidates.push((monitor.left + x, monitor.top + y));
        }
    }
    let mut ready = None;
    for (x, y) in candidates {
        if (x, y) != test_center() {
            // La ventana de prueba automática mide exactamente 64 por 64.
            unsafe {
                SetWindowPos(
                    receiver.0,
                    Some(HWND_TOPMOST),
                    x - 32,
                    y - 32,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )
                .unwrap();
            }
        }
        let point = POINT { x, y };
        let until = Instant::now() + Duration::from_millis(350);
        while Instant::now() < until {
            window::pump();
            if unsafe { WindowFromPoint(point) } == receiver.0 {
                ready = Some(point);
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if ready.is_some() {
            break;
        }
        let mut actual = RECT::default();
        unsafe {
            GetWindowRect(receiver.0, &mut actual).unwrap();
            let mut class = [0u16; 128];
            let target = WindowFromPoint(point);
            let count = GetClassNameW(target, &mut class);
            println!(
                "Receiver {actual:?}, visible={}, point {x},{y} unavailable before overlay, class={}, has_foreground={}",
                IsWindowVisible(receiver.0).as_bool(),
                String::from_utf16_lossy(&class[..count.max(0) as usize]),
                !GetForegroundWindow().is_invalid(),
            );
        }
    }
    let point = ready.expect("no test receiver available before overlay");
    let (x, y) = (point.x, point.y);
    let before = unsafe { GetForegroundWindow() };
    assert_eq!(unsafe { WindowFromPoint(point) }, receiver.0);
    overlay.show(&bitmap, (x, y)).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    window::pump();
    assert_eq!(unsafe { GetForegroundWindow() }, before);
    assert_eq!(
        unsafe { WindowFromPoint(point) },
        receiver.0,
        "opaque center intercepted a click"
    );
    let h = overlay.handle();
    let ex = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
    for f in [
        WS_EX_LAYERED,
        WS_EX_TRANSPARENT,
        WS_EX_NOACTIVATE,
        WS_EX_TOPMOST,
        WS_EX_TOOLWINDOW,
    ] {
        assert_eq!(ex & f.0, f.0);
    }
    let mut bounds = RECT::default();
    unsafe {
        GetWindowRect(h, &mut bounds).unwrap();
    }
    assert_eq!(
        (
            (bounds.left + bounds.right) / 2,
            (bounds.top + bounds.bottom) / 2
        ),
        (x, y)
    );
    // Muestreo puntual del centro y de un píxel transparente en nuestra ventana.
    let (pixel, corner) = unsafe {
        let dc = GetDC(None);
        let center = GetPixel(dc, x, y);
        let corner = GetPixel(dc, bounds.left + 1, bounds.top + 1);
        let _ = ReleaseDC(None, dc);
        (center.0, corner.0)
    };
    println!(
        "Center {x},{y}; BGR = {pixel:06x}; corner = {corner:06x}; focus unchanged, hit target is the receiver"
    );
    assert_eq!(pixel & 0xffffff, 0xff);
    assert_ne!(corner & 0xffffff, 0xff);
    if std::env::var_os("VERTICE_CLICK_TEST").is_some() {
        let until = Instant::now() + Duration::from_secs(60);
        let mut clicked = false;
        let mut focus = before;
        while !clicked && Instant::now() < until {
            // Al activar el receptor se reproduce el mismo ajuste de orden
            // que hace Desktop con un evento de primer plano.
            let foreground = unsafe { GetForegroundWindow() };
            if focus != foreground {
                focus = foreground;
                overlay.raise().unwrap();
            }
            let mut msg = MSG::default();
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_LBUTTONDOWN && msg.hwnd == receiver.0 {
                        let mut at = POINT {
                            x: msg.lParam.0 as i16 as i32,
                            y: (msg.lParam.0 >> 16) as i16 as i32,
                        };
                        ClientToScreen(receiver.0, &mut at).ok().unwrap();
                        let dx = i64::from(x) - i64::from(at.x);
                        let dy = i64::from(y) - i64::from(at.y);
                        println!("Receiver pressed at {},{}", at.x, at.y);
                        if dx * dx + dy * dy <= 12 * 12 {
                            let dc = GetDC(None);
                            let color = GetPixel(dc, at.x, at.y).0;
                            let _ = ReleaseDC(None, dc);
                            println!("Received click at {},{} · BGR = {color:06x}", at.x, at.y);
                            clicked |= (color & 0xffffff) == 0xff;
                        }
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            if !unsafe { IsWindowVisible(receiver.0) }.as_bool() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(clicked, "click center to verify delivery");
    }
    let after_input = unsafe { GetForegroundWindow() };
    assert_ne!(after_input, h, "overlay took focus");
    if std::env::var_os("VERTICE_CLICK_TEST").is_none() {
        assert_eq!(after_input, before);
    }
    overlay.hide();
    assert!(!unsafe { IsWindowVisible(h) }.as_bool());
    assert_eq!(unsafe { GetForegroundWindow() }, after_input);
}

#[test]
fn offline_update_integrity() {
    assert_eq!(
        vertice::native::shell::checksum(b"abc").unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
#[ignore = "Requiere una sesión interactiva de Windows"]
fn shortcut_conflict_is_reported_and_released() {
    let first = Receiver::new();
    let second = Receiver::new();
    let mut a = Hotkeys::new(first.0);
    let mut b = Hotkeys::new(second.0);
    let mut keys = Shortcut::defaults();
    for key in &mut keys {
        key.alt = true;
    }
    let initial = a.bind(&keys);
    assert!(initial.is_empty(), "Existing conflicts {initial:?}");
    assert_eq!(b.bind(&keys).len(), COMMANDS);
    drop(a);
    assert!(b.bind(&keys).is_empty());
}

#[test]
#[ignore = "Requiere una sesión interactiva de Windows"]
fn emergency_is_immediate_even_before_returning_to_the_event_loop() {
    let editor = window::Window::new().unwrap();
    let mut overlay = Overlay::create().unwrap();
    let data = Settings::default();
    let pm = Renderer::default()
        .draw(data.design(), 1., 0., false)
        .unwrap();
    for id in [2, 6] {
        overlay.show(&pm, test_center()).unwrap();
        assert!(unsafe { IsWindowVisible(overlay.handle()) }.as_bool());
        // Llamada a nuestro propio WndProc en este mismo hilo. Sin inyectar
        // entrada del sistema ni llamar a ventanas de otras aplicaciones.
        unsafe {
            SendMessageW(editor.hwnd, WM_HOTKEY, Some(WPARAM(id)), None);
        }
        assert!(!unsafe { IsWindowVisible(overlay.handle()) }.as_bool());
        assert!(
            window::take()
                .into_iter()
                .any(|s| matches!(s,window::Signal::Hotkey(i) if i+1 == id))
        );
        overlay.hide();
    }
}
