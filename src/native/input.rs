use egui::{Event, Key, Modifiers, PointerButton, RawInput, Rect, ViewportId, pos2, vec2};
use windows::Win32::{
    Foundation::HWND,
    UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub const MOUSE_LEAVE: u32 = 0x02a3;
pub const INPUT_MESSAGES: &[u32] = &[
    WM_CHAR,
    WM_KEYDOWN,
    WM_KEYUP,
    WM_MOUSEMOVE,
    WM_LBUTTONDOWN,
    WM_LBUTTONUP,
    WM_RBUTTONDOWN,
    WM_RBUTTONUP,
    WM_MBUTTONDOWN,
    WM_MBUTTONUP,
    WM_MOUSEWHEEL,
    WM_MOUSEHWHEEL,
    MOUSE_LEAVE,
    WM_SETFOCUS,
    WM_KILLFOCUS,
];

fn key(code: usize) -> Option<Key> {
    Some(match code {
        8 => Key::Backspace,
        9 => Key::Tab,
        13 => Key::Enter,
        27 => Key::Escape,
        32 => Key::Space,
        33 => Key::PageUp,
        34 => Key::PageDown,
        35 => Key::End,
        36 => Key::Home,
        37 => Key::ArrowLeft,
        38 => Key::ArrowUp,
        39 => Key::ArrowRight,
        40 => Key::ArrowDown,
        45 => Key::Insert,
        46 => Key::Delete,
        187 => Key::Equals,
        189 => Key::Minus,
        190 => Key::Period,
        48..=57 | 65..=90 => Key::from_name(&(code as u8 as char).to_string())?,
        96..=105 => Key::from_name(&(code - 96).to_string())?,
        112..=123 => Key::from_name(&format!("F{}", code - 111))?,
        _ => return None,
    })
}
pub fn modifiers() -> Modifiers {
    // Lectura del estado de teclas del mensaje del hilo actual.
    let down = |vk: VIRTUAL_KEY| unsafe { GetKeyState(vk.0 as i32) < 0 };
    let ctrl = down(VK_CONTROL);
    Modifiers {
        alt: down(VK_MENU),
        ctrl,
        shift: down(VK_SHIFT),
        mac_cmd: false,
        command: ctrl,
    }
}

/// En una pantalla con escala alta, conserva un espacio útil mínimo para
/// ambas columnas del editor. Ratón y dibujo usan el mismo factor efectivo.
pub fn fit_scale(size: (u32, u32), preferred: f32) -> f32 {
    preferred
        .min(size.0 as f32 / 744.)
        .min(size.1 as f32 / 470.)
        .max(0.5)
}

#[derive(Default)]
pub struct Input {
    events: Vec<Event>,
    high: Option<u16>,
    tracking: bool,
}
impl Input {
    pub fn message(&mut self, h: HWND, scale: f32, m: u32, w: usize, l: isize, mods: Modifiers) {
        let point = pos2(l as i16 as f32 / scale, (l >> 16) as i16 as f32 / scale);
        match m {
            WM_MOUSEMOVE => {
                if !self.tracking {
                    let mut tracker = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        ..Default::default()
                    };
                    // El puntero sólo es usado durante TrackMouseEvent.
                    self.tracking = unsafe { TrackMouseEvent(&mut tracker) }.is_ok();
                }
                self.events.push(Event::PointerMoved(point));
            }
            MOUSE_LEAVE => {
                self.tracking = false;
                self.events.push(Event::PointerGone)
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN
            | WM_MBUTTONUP => {
                let pressed = matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN);
                let button = match m {
                    WM_LBUTTONDOWN | WM_LBUTTONUP => PointerButton::Primary,
                    WM_RBUTTONDOWN | WM_RBUTTONUP => PointerButton::Secondary,
                    _ => PointerButton::Middle,
                };
                // Captura de arrastre sólo en la interfaz, nunca en la superposición.
                unsafe {
                    if pressed {
                        SetCapture(h);
                    } else if GetCapture() == h {
                        let _ = ReleaseCapture();
                    }
                }
                self.events.push(Event::PointerMoved(point));
                self.events.push(Event::PointerButton {
                    pos: point,
                    button,
                    pressed,
                    modifiers: mods,
                });
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                let d = (w >> 16) as i16 as f32 / 120.;
                let delta = if m == WM_MOUSEWHEEL {
                    vec2(0., d * 3.)
                } else {
                    vec2(-d * 3., 0.)
                };
                self.events.push(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta,
                    modifiers: mods,
                    phase: egui::TouchPhase::Move,
                });
            }
            WM_CHAR => {
                let unit = w as u16;
                if (0xd800..=0xdbff).contains(&unit) {
                    self.high = Some(unit);
                    return;
                }
                let c = if let Some(high) = self.high.take() {
                    char::decode_utf16([high, unit]).next().and_then(Result::ok)
                } else {
                    char::from_u32(w as u32)
                };
                if let Some(c) = c.filter(|c| !c.is_control() && (!mods.ctrl || mods.alt)) {
                    self.events.push(Event::Text(c.to_string()));
                }
            }
            WM_KEYDOWN | WM_KEYUP => {
                if let Some(key) = key(w) {
                    let pressed = m == WM_KEYDOWN;
                    if pressed && mods.ctrl && !mods.alt {
                        match key {
                            Key::C => self.events.push(Event::Copy),
                            Key::X => self.events.push(Event::Cut),
                            Key::V => {
                                if let Ok(text) = super::shell::paste(h) {
                                    self.events.push(Event::Paste(text))
                                }
                            }
                            _ => {}
                        }
                    }
                    self.events.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: pressed && l & (1 << 30) != 0,
                        modifiers: mods,
                    });
                }
            }
            WM_SETFOCUS | WM_KILLFOCUS => self.events.push(Event::WindowFocused(m == WM_SETFOCUS)),
            _ => {}
        }
    }
    pub fn take(&mut self, h: HWND, size: (u32, u32), time: f64, zoom: f32) -> RawInput {
        // Las posiciones de ratón y el rectángulo usan el mismo factor DPI.
        let native = unsafe { GetDpiForWindow(h) }.max(96) as f32 / 96.;
        let dpi = fit_scale(size, native * zoom) / zoom;
        let focused = unsafe { GetForegroundWindow() } == h;
        let mut raw = RawInput {
            events: std::mem::take(&mut self.events),
            focused,
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(size.0 as f32, size.1 as f32) / (dpi * zoom),
            )),
            modifiers: modifiers(),
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let vp = raw.viewports.get_mut(&ViewportId::ROOT).unwrap();
        vp.native_pixels_per_point = Some(dpi);
        vp.focused = Some(focused);
        vp.inner_rect = raw.screen_rect;
        raw
    }
}

pub fn set_cursor(icon: egui::CursorIcon) {
    use egui::CursorIcon::*;
    let id = match icon {
        PointingHand => IDC_HAND,
        Text | VerticalText => IDC_IBEAM,
        ResizeHorizontal | ResizeEast | ResizeWest => IDC_SIZEWE,
        ResizeVertical | ResizeNorth | ResizeSouth => IDC_SIZENS,
        Crosshair => IDC_CROSS,
        Move | Grab | Grabbing => IDC_SIZEALL,
        NotAllowed => IDC_NO,
        _ => IDC_ARROW,
    };
    // Los cursores del sistema son compartidos.
    unsafe {
        if let Ok(cursor) = LoadCursorW(std::option::Option::None, id) {
            SetCursor(Some(cursor));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidpi_and_small_work_areas_keep_the_complete_editor_accessible() {
        for size in [
            (744, 470),
            (1264, 605),
            (1280, 720),
            (1904, 1001),
            (2560, 1440),
            (3440, 1440),
            (3840, 2160),
        ] {
            for preferred in [1., 1.25, 1.5, 2., 3.] {
                let scale = fit_scale(size, preferred);
                assert!(scale <= preferred);
                assert!(size.0 as f32 / scale >= 743.9);
                assert!(size.1 as f32 / scale >= 469.9);
            }
        }
    }
}
