use super::editor::slider;
use super::*;
use crate::model::{Performance, Visibility};
use std::collections::HashSet;

fn subtitle(ui: &mut Ui, p: Palette, text: impl Into<String>) {
    ui.label(RichText::new(text).size(14.).color(p.muted));
}
fn title(ui: &mut Ui, text: &str) {
    ui.label(heavy(text, 18.));
}
fn col(ui: &mut Ui, r: Rect, p: Palette, id: &str) -> Ui {
    panel(ui, r, p);
    child(ui, id, r.shrink(17.))
}
fn scroll(ui: &mut Ui, id: &str, draw: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - 8.).max(60.));
            draw(ui);
        });
}
impl Studio {
    pub(super) fn profiles(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let w = (r.width() * 0.35).clamp(245., 363.);
        let mut left = col(ui, area(r, 0., 0., w, r.height()), p, "profile-list");
        left.horizontal_wrapped(|ui| {
            if ui
                .button(l.t("+  Crear perfil", "+  New profile"))
                .clicked()
            {
                self.name_action(NameAction::NewProfile)
            }
            if tool(
                ui,
                p,
                IMPORT,
                l.t("Importar perfil", "Import profile"),
                false,
            ) {
                self.tasks.push(Task::File(FileAction::OpenProfile))
            }
            if tool(
                ui,
                p,
                EXPORT,
                l.t("Exportar perfil", "Export profile"),
                false,
            ) {
                self.tasks.push(Task::File(FileAction::SaveProfile))
            }
        });
        left.separator();
        scroll(&mut left, "profiles", |ui| {
            for (i, profile) in self.data.profiles.iter().enumerate() {
                let selected = i == self.data.current;
                let (line, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 59.), Sense::click());
                if selected || resp.hovered() {
                    ui.painter()
                        .rect_filled(line, 9, if selected { p.soft } else { p.input });
                }
                let fg = if selected { p.accent } else { p.text };
                ui.painter().text(
                    line.left_center() + vec2(22., 0.),
                    Align2::CENTER_CENTER,
                    GAME,
                    symbol(18.),
                    fg,
                );
                ellipsis(
                    ui,
                    area(line, 44., 6., line.width() - 54., 24.),
                    &profile.name,
                    bold(16.),
                    fg,
                );
                let game = if profile.process.is_empty() {
                    l.t("Selección manual", "Manual selection")
                } else {
                    &profile.process
                };
                ellipsis(
                    ui,
                    area(line, 44., 30., line.width() - 54., 21.),
                    game,
                    FontId::proportional(13.),
                    p.muted,
                );
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.data.current = i
                }
            }
        });
        let mut right = col(
            ui,
            area(r, w + 16., 0., r.width() - w - 16., r.height()),
            p,
            "profile-settings",
        );
        scroll(&mut right, "profile-editor", |ui| {
            title(ui, &self.data.profile().name);
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Renombrar", "Rename")).clicked() {
                    self.name_action(NameAction::RenameProfile)
                }
                if ui.button(l.t("Duplicar", "Duplicate")).clicked() {
                    self.name_action(NameAction::DuplicateProfile)
                }
                if ui
                    .add_enabled(
                        self.data.profiles.len() > 1,
                        Button::new(l.t("Eliminar", "Delete")),
                    )
                    .clicked()
                {
                    self.dialog = Some(Dialog::DeleteProfile)
                }
            });
            ui.separator();
            ui.label(l.t("Mira", "Reticle"));
            let mut selected = self.data.profile().design;
            ComboBox::from_id_salt("profile-design")
                .width(ui.available_width())
                .selected_text(self.data.design().name.clone())
                .show_ui(ui, |ui| {
                    for d in &self.data.library {
                        ui.selectable_value(&mut selected, d.id, &d.name);
                    }
                });
            self.data.profile_mut().design = selected;
            ui.checkbox(
                &mut self.data.prefs.auto,
                l.t(
                    "Cambiar según el juego activo",
                    "Switch when a game gains focus",
                ),
            );
            let name = &mut self.data.profile_mut().process;
            ui.horizontal(|ui| {
                let mut input = name.clone();
                ui.add(
                    TextEdit::singleline(&mut input)
                        .char_limit(160)
                        .desired_width((ui.available_width() - 110.).max(96.))
                        .hint_text(l.t("juego.exe", "game.exe")),
                );
                if input.len() <= 256
                    && !input
                        .chars()
                        .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
                {
                    *name = input
                }
                if ui.button(l.t("Elegir…", "Browse…")).clicked() {
                    self.tasks.push(Task::File(FileAction::PickExe))
                }
            });
            let active = self.data.profile();
            if !active.process.is_empty()
                && self
                    .data
                    .profiles
                    .iter()
                    .take(self.data.current)
                    .any(|v| v.process.eq_ignore_ascii_case(&active.process))
            {
                ui.colored_label(
                    p.danger,
                    l.t(
                        "Otro perfil anterior ya usa este proceso y tiene prioridad.",
                        "An earlier profile already uses this process and takes priority.",
                    ),
                );
            } else {
                subtitle(
                    ui,
                    p,
                    l.t(
                        "Usa el nombre del ejecutable. El cambio automático es \
                     opcional para todos los perfiles.",
                        "Use the executable name. Automatic switching is optional \
                     across profiles.",
                    ),
                );
            }
            ui.separator();
            self.placement_controls(ui, l);
        });
    }
    fn placement_controls(&mut self, ui: &mut Ui, l: Lang) {
        let profile = self.data.profile_mut();
        ui.checkbox(
            &mut profile.follow_window,
            l.t(
                "Centrar en la ventana activa",
                "Center on foreground window",
            ),
        );
        let primary = l.t("Pantalla principal", "Primary display");
        let name = if profile.display.is_empty() {
            primary.to_string()
        } else {
            self.system
                .displays
                .iter()
                .find(|d| d.name == profile.display)
                .map(|d| d.label())
                .unwrap_or_else(|| {
                    l.t("Desconectada · usando principal", "Offline · using primary")
                        .into()
                })
        };
        ui.add_enabled_ui(!profile.follow_window, |ui| {
            ComboBox::from_id_salt("monitor")
                .width(ui.available_width())
                .selected_text(name)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut profile.display, String::new(), primary);
                    for display in &self.system.displays {
                        ui.selectable_value(
                            &mut profile.display,
                            display.name.clone(),
                            display.label(),
                        );
                    }
                });
        });
        slider(
            ui,
            l.t("Escala del perfil", "Profile scale"),
            &mut profile.scale,
            0.25..=4.,
            0.05,
        );
        ui.label(l.t("Desplazamiento en píxeles", "Offset in pixels"));
        ui.horizontal_wrapped(|ui| {
            for (label, value) in [("X", &mut profile.x), ("Y", &mut profile.y)] {
                ui.label(label);
                ui.add_sized(
                    [69., 29.],
                    DragValue::new(value).speed(1.).range(-32768..=32768),
                );
            }
            if ui.button(l.t("Centrar", "Center")).clicked() {
                profile.center();
            }
        });
        ui.horizontal(|ui| {
            for (icon, dx, dy) in [(BACK, -1, 0), (UP, 0, -1), (DOWN, 0, 1), (NEXT, 1, 0)] {
                if ui
                    .button(RichText::new(icon).font(symbol(15.)))
                    .on_hover_text(l.t("Mover un píxel", "Move one pixel"))
                    .clicked()
                {
                    profile.x = (profile.x + dx).clamp(-32768, 32768);
                    profile.y = (profile.y + dy).clamp(-32768, 32768);
                }
            }
        });
    }
    pub(super) fn overlay(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let w = (r.width() * 0.49).max(322.);
        let mut left = col(ui, area(r, 0., 0., w, r.height()), p, "placement");
        scroll(&mut left, "position", |ui| {
            title(ui, l.t("Posición y escala", "Position and scale"));
            subtitle(
                ui,
                p,
                format!(
                    "{}  ·  {}",
                    self.data.profile().name,
                    self.data.design().name
                ),
            );
            self.placement_controls(ui, l);
            ui.separator();
            if let Some((x, y)) = self.system.center {
                ui.colored_label(
                    p.accent,
                    format!("{}    X  {x}     Y  {y}", l.t("Centro", "Center")),
                );
            }
            if ui
                .button(if self.system.calibrating {
                    l.t("Finalizar calibración", "Finish calibration")
                } else {
                    l.t("Calibrar en pantalla", "Calibrate on screen")
                })
                .clicked()
            {
                self.system.calibrating = !self.system.calibrating;
            }
            subtitle(
                ui,
                p,
                l.t(
                    "La calibración añade un anillo de referencia temporal. \
                     Pulsa Esc o cambia de sección para terminar.",
                    "Calibration adds a temporary reference ring. Press Esc or \
                     switch sections to finish.",
                ),
            );
            ui.separator();
            title(ui, l.t("Visibilidad", "Visibility"));
            let choices = [
                (
                    Visibility::Always,
                    l.t("Siempre que esté activa", "Whenever enabled"),
                ),
                (
                    Visibility::HoldRight,
                    l.t("Al mantener el botón derecho", "Hold right mouse button"),
                ),
                (
                    Visibility::HideRight,
                    l.t("Ocultar con el botón derecho", "Hide while right-clicking"),
                ),
                (
                    Visibility::HoldLeftTrigger,
                    l.t(
                        "Con gatillo izquierdo · mando 1",
                        "Hold left trigger · controller 1",
                    ),
                ),
            ];
            for (mode, name) in choices {
                ui.radio_value(&mut self.data.prefs.visibility, mode, name);
            }
        });
        let mut right = col(
            ui,
            area(r, w + 16., 0., r.width() - w - 16., r.height()),
            p,
            "diagnostics",
        );
        scroll(&mut right, "screens", |ui| {
            title(ui, l.t("Pantallas detectadas", "Connected displays"));
            if ui
                .button(l.t("Actualizar pantallas", "Refresh displays"))
                .clicked()
            {
                self.tasks.push(Task::Refresh)
            }
            for display in &self.system.displays {
                ui.label(display.label());
                subtitle(
                    ui,
                    p,
                    format!(
                        "X {}   Y {}    ·   {} DPI   {}",
                        display.area.left,
                        display.area.top,
                        display.dpi,
                        if display.primary {
                            l.t("Principal", "Primary")
                        } else {
                            ""
                        }
                    ),
                );
            }
            ui.separator();
            title(ui, l.t("Diagnóstico", "Diagnostics"));
            ui.label(if self.system.software {
                "Direct3D 11 · WARP"
            } else {
                "Direct3D 11 · GPU"
            });
            subtitle(
                ui,
                p,
                if self.system.shown {
                    l.t("Win32 · Mira visible", "Win32 · Reticle visible")
                } else {
                    l.t("Win32 · Mira oculta", "Win32 · Reticle hidden")
                },
            );
            subtitle(
                ui,
                p,
                if self.system.tracking {
                    l.t("Eventos de ventana disponibles", "Window events available")
                } else {
                    l.t("Seguimiento de ventana limitado", "Limited window tracking")
                },
            );
            if self.system.empty {
                ui.colored_label(
                    p.danger,
                    l.t(
                        "La mira es transparente. Activa una capa y revisa su \
                     opacidad y la de Efectos.",
                        "The reticle is transparent. Enable a layer and check its \
                     opacity and the opacity under Effects.",
                    ),
                );
            } else if self.system.outside {
                ui.colored_label(
                    p.danger,
                    l.t(
                        "La posición queda fuera de las pantallas conectadas. Pulsa \
                     Centrar o elige otra pantalla.",
                        "The reticle lies outside the connected displays. Click \
                     Center or choose another display.",
                    ),
                );
            } else if self.system.no_controller {
                ui.colored_label(
                    p.danger,
                    l.t(
                        "No se detecta el primer mando XInput. Conéctalo o elige \
                     otra condición.",
                        "XInput controller 1 is unavailable. Connect it or choose \
                     another condition.",
                    ),
                );
            } else if self.data.prefs.active && !self.system.shown {
                subtitle(
                    ui,
                    p,
                    l.t(
                        "Comprueba la condición de visibilidad y la pantalla seleccionada.",
                        "Check the visibility condition and selected display.",
                    ),
                );
            }
            if !self.system.process.is_empty() {
                subtitle(
                    ui,
                    p,
                    format!(
                        "{}   {}",
                        l.t("Último proceso", "Last process"),
                        self.system.process
                    ),
                );
            }
            ui.separator();
            title(ui, l.t("Compatibilidad", "Compatibility"));
            subtitle(
                ui,
                p,
                l.t(
                    "Usa modo ventana o pantalla completa sin bordes en juegos \
                     que permitan superposiciones. En pantalla exclusiva o con \
                     bloqueo del juego, la mira puede quedar oculta.",
                    "Use windowed or borderless mode in games that allow \
                     overlays. Exclusive fullscreen and games that block \
                     overlays may hide the reticle.",
                ),
            );
            let label = format!(
                "{}   ·   {}",
                l.command(5),
                self.data.prefs.shortcuts[5].label()
            );
            if ui.button(RichText::new(label).color(p.danger)).clicked() {
                self.data.shortcut(5);
                self.system.calibrating = false
            }
        });
    }
    pub(super) fn preferences(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let mut body = col(ui, r, p, "settings");
        body.horizontal_wrapped(|ui| {
            for (id, name) in [
                l.t("General", "General"),
                l.t("Atajos", "Shortcuts"),
                l.t("Datos y versión", "Data and version"),
            ]
            .into_iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.settings_tab, id, name);
            }
        });
        body.separator();
        scroll(&mut body, "settings-scroll", |ui| match self.settings_tab {
            0 => self.general(ui, p, l),
            1 => self.hotkeys(ui, p, l),
            _ => self.backup(ui, p, l),
        });
    }
    fn general(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        let prefs = &mut self.data.prefs;
        title(ui, l.t("Apariencia", "Appearance"));
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Idioma", "Language"));
            ui.selectable_value(&mut prefs.english, false, "Español");
            ui.selectable_value(&mut prefs.english, true, "English");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Tema", "Theme"));
            ui.selectable_value(&mut prefs.light, false, l.t("Oscuro", "Dark"));
            ui.selectable_value(&mut prefs.light, true, l.t("Claro", "Light"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Acento", "Accent"));
            for c in [
                [102, 243, 191],
                [108, 186, 255],
                [185, 149, 255],
                [255, 119, 179],
                [255, 184, 96],
            ] {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.), Sense::click());
                ui.painter().circle_filled(r.center(), 10., rgb(c));
                if prefs.accent == c || resp.hovered() || resp.has_focus() {
                    ui.painter()
                        .circle_stroke(r.center(), 12., Stroke::new(1.5, p.text));
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    prefs.accent = c
                }
            }
            ui.color_edit_button_srgb(&mut prefs.accent);
        });
        ui.checkbox(
            &mut prefs.reduced,
            l.t(
                "Reducir movimiento y pausar animaciones",
                "Reduce motion and pause animations",
            ),
        );
        ui.checkbox(
            &mut prefs.tutorial,
            l.t("Mostrar consejo de inicio", "Show getting started tip"),
        );
        ui.separator();
        title(ui, l.t("Windows y rendimiento", "Windows and performance"));
        ui.add_enabled(
            self.system.tray,
            Checkbox::new(
                &mut prefs.tray,
                l.t("Minimizar a la bandeja", "Minimize to tray"),
            ),
        );
        if !self.system.tray {
            ui.colored_label(
                p.danger,
                l.t("Bandeja no disponible", "System tray unavailable"),
            );
        }
        let mut startup = self.system.startup;
        if ui
            .checkbox(
                &mut startup,
                l.t("Iniciar con Windows", "Launch at sign-in"),
            )
            .changed()
        {
            self.tasks.push(Task::Startup(startup))
        }
        ui.horizontal_wrapped(|ui| {
            for (perf, name) in [
                (Performance::Auto, l.t("Automático", "Auto")),
                (Performance::Eco, l.t("Ahorro", "Power saving")),
                (Performance::Fast, l.t("Máximo rendimiento", "Performance")),
            ] {
                ui.selectable_value(&mut prefs.perf, perf, name);
            }
        });
        subtitle(
            ui,
            p,
            l.t(
                "La mira estática se actualiza al cambiar. Las animaciones \
                     se limitan a 30, 12 o 60 cuadros por segundo, \
                     respectivamente.",
                "Static reticles update on change. Animation targets are 30, \
                     12 or 60 frames per second respectively.",
            ),
        );
    }
    fn hotkeys(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        title(ui, l.t("Atajos globales", "Global shortcuts"));
        subtitle(
            ui,
            p,
            l.t(
                "Para letras y números, activa Ctrl o Alt. F1 a F11 también \
                     funcionan sin modificadores.",
                "Letters and numbers require Ctrl or Alt. F1 to F11 can also \
                     work alone.",
            ),
        );
        for (i, shortcut) in self.key_draft.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let conflict = self.system.conflicts.contains(&i);
                    ui.add_sized(
                        [148., 31.],
                        Label::new(RichText::new(l.command(i)).color(if conflict {
                            p.danger
                        } else {
                            p.text
                        }))
                        .halign(Align::Min),
                    );
                    ui.checkbox(&mut shortcut.ctrl, "Ctrl");
                    ui.checkbox(&mut shortcut.alt, "Alt");
                    ui.checkbox(&mut shortcut.shift, "Shift");
                    let label = |key: u8| {
                        if key >= 112 {
                            format!("F{}", key - 111)
                        } else {
                            (key as char).to_string()
                        }
                    };
                    ComboBox::from_id_salt("key")
                        .width(72.)
                        .selected_text(label(shortcut.key))
                        .show_ui(ui, |ui| {
                            for key in (112..=122).chain(b'A'..=b'Z').chain(b'0'..=b'9') {
                                ui.selectable_value(&mut shortcut.key, key, label(key));
                            }
                        });
                });
            });
        }
        let valid = self.key_draft.iter().all(|s| s.valid())
            && self.key_draft.iter().collect::<HashSet<_>>().len() == COMMANDS;
        if !valid {
            ui.colored_label(
                p.danger,
                l.t(
                    "Hay combinaciones duplicadas o inválidas.",
                    "Duplicate or invalid combinations.",
                ),
            );
        }
        if !self.system.conflicts.is_empty() {
            ui.colored_label(
                p.danger,
                l.t(
                    "Windows rechazó los atajos en rojo. Cambia la combinación o \
                     cierra la otra aplicación.",
                    "Windows rejected the shortcuts in red. Change them or close \
                     the other app.",
                ),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(valid, Button::new(l.t("Aplicar atajos", "Apply shortcuts")))
                .clicked()
            {
                self.tasks.push(Task::Bind(self.key_draft))
            }
            if ui
                .button(l.t("Restaurar atajos", "Restore shortcuts"))
                .clicked()
            {
                self.key_draft = Shortcut::defaults();
                self.tasks.push(Task::Bind(self.key_draft))
            }
        });
        ui.separator();
        subtitle(
            ui,
            p,
            l.t(
                "Emergencia apaga la mira, termina la calibración y detiene \
                     el cambio automático de perfil.",
                "Emergency off hides the reticle, ends calibration and stops \
                     automatic profile switching.",
            ),
        );
    }
    fn backup(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        title(ui, l.t("Copia de seguridad", "Backup"));
        subtitle(
            ui,
            p,
            l.t(
                "Incluye la biblioteca, los recursos importados, los \
                 perfiles y las preferencias.",
                "Includes the library, imported resources, profiles and preferences.",
            ),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button(l.t("Guardar copia…", "Save backup…")).clicked() {
                self.tasks.push(Task::File(FileAction::SaveBackup))
            }
            if ui
                .button(l.t("Restaurar copia…", "Restore backup…"))
                .clicked()
            {
                self.tasks.push(Task::File(FileAction::OpenBackup))
            }
            if ui
                .button(RichText::new(l.t("Valores de fábrica", "Factory reset")).color(p.danger))
                .clicked()
            {
                self.dialog = Some(Dialog::Factory)
            }
        });
        ui.separator();
        title(ui, l.t("Datos locales", "Local data"));
        subtitle(ui, p, self.system.data.display().to_string());
        if ui
            .button(l.t("Abrir carpeta de datos y registros", "Open data and logs"))
            .clicked()
        {
            self.tasks.push(Task::OpenFolder)
        }
        ui.separator();
        let mode = if self.system.portable {
            l.t("Portátil", "Portable")
        } else {
            l.t("Usuario actual", "Current user")
        };
        ui.label(heavy(
            format!(
                "Vértice  {}  ·  {}  ·  {}",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::ARCH,
                mode
            ),
            17.,
        ));
        subtitle(
            ui,
            p,
            l.t(
                "Actualización manual. Pega el SHA-256 del instalador \
                     obtenido de una fuente de confianza y selecciona el archivo \
                     para verificarlo.",
                "Manual update. Paste the installer SHA-256 from a trusted \
                     source and select the file to verify it.",
            ),
        );
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.digest)
                    .char_limit(64)
                    .desired_width(330.)
                    .hint_text("SHA-256"),
            );
            let valid =
                self.digest.len() == 64 && self.digest.bytes().all(|c| c.is_ascii_hexdigit());
            if ui
                .add_enabled(
                    valid,
                    Button::new(l.t("Verificar instalador…", "Verify installer…")),
                )
                .clicked()
            {
                self.tasks.push(Task::Verify(self.digest.clone()));
            }
        });
        if ui
            .button(l.t("Ver guía rápida", "Open quick guide"))
            .clicked()
        {
            self.dialog = Some(Dialog::Help)
        }
    }
}
