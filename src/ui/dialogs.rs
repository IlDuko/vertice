use super::*;
use crate::model::{Layer, Profile, valid_name};

impl Studio {
    pub(super) fn name_action(&mut self, action: NameAction) {
        let l = self.lang();
        let numbered = |name: &str| {
            format!(
                "{} {}",
                name.chars().take(54).collect::<String>(),
                l.t("copia", "copy")
            )
        };
        let name = match action {
            NameAction::Create => l.t("Mi mira", "My reticle").into(),
            NameAction::Duplicate => numbered(&self.data.design().name),
            NameAction::Rename => self.data.design().name.clone(),
            NameAction::NewProfile => l.t("Nuevo perfil", "New profile").into(),
            NameAction::DuplicateProfile => numbered(&self.data.profile().name),
            NameAction::RenameProfile => self.data.profile().name.clone(),
        };
        self.focus_name = true;
        self.dialog = Some(Dialog::Name(action, name))
    }
    fn apply_name(&mut self, action: NameAction, name: &str) {
        let name = name.trim().to_owned();
        match action {
            NameAction::Create => {
                let d = Design::new(1, &name, Category::Custom, vec![Layer::default()]);
                self.data.add(d);
                self.page = Page::Editor;
            }
            NameAction::Duplicate => {
                let mut d = self.data.design().clone();
                d.name = name;
                d.favorite = false;
                self.data.add(d);
                self.stars = false;
                self.search.clear();
                self.category = None;
            }
            NameAction::Rename => self.data.design_mut().name = name,
            NameAction::NewProfile | NameAction::DuplicateProfile => {
                let base = if matches!(action, NameAction::DuplicateProfile) {
                    self.data.profile().clone()
                } else {
                    Profile {
                        design: self.data.profile().design,
                        ..Default::default()
                    }
                };
                self.data.current = self.data.profiles.len();
                self.data.profiles.push(Profile {
                    name,
                    process: String::new(),
                    ..base
                });
            }
            NameAction::RenameProfile => self.data.profile_mut().name = name,
        }
    }
    pub(super) fn dialogs(&mut self, ctx: &Context, p: Palette, l: Lang) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let mut accept = false;
        let mut cancel = false;
        let modal = Modal::new(Id::new("studio-dialog")).show(ctx, |ui| {
            ui.set_width(435.);
            let mut valid = true;
            let destructive = matches!(
                dialog,
                Dialog::Factory | Dialog::DeleteDesign | Dialog::DeleteProfile | Dialog::Restore(_)
            );
            match &mut dialog {
                Dialog::Name(action, name) => {
                    let title = match action {
                        NameAction::Create => l.t("Crear mira", "Create reticle"),
                        NameAction::NewProfile => l.t("Crear perfil", "Create profile"),
                        NameAction::Duplicate | NameAction::DuplicateProfile => {
                            l.t("Duplicar", "Duplicate")
                        }
                        _ => l.t("Renombrar", "Rename"),
                    };
                    ui.heading(title);
                    let response = ui.add(
                        TextEdit::singleline(name)
                            .char_limit(64)
                            .desired_width(f32::INFINITY),
                    );
                    if std::mem::take(&mut self.focus_name) {
                        response.request_focus();
                        if let Some(mut state) = TextEdit::load_state(ctx, response.id) {
                            let start = egui::text::CCursor::new(0);
                            let end = egui::text::CCursor::new(name.chars().count());
                            state
                                .cursor
                                .set_char_range(Some(egui::text::CCursorRange::two(start, end)));
                            state.store(ctx, response.id);
                        }
                    }
                    valid = valid_name(name);
                    if !valid {
                        ui.colored_label(p.danger, l.t("Escribe un nombre", "Enter a name"));
                    }
                    if valid && response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        accept = true
                    }
                }
                Dialog::DeleteDesign => {
                    ui.heading(l.t("Eliminar mira", "Delete reticle"));
                    ui.label(format!("“{}”", self.data.design().name));
                    ui.label(l.t(
                        "Los perfiles que la usan pasarán a la primera mira disponible.",
                        "Profiles using it will switch to the first available reticle.",
                    ));
                }
                Dialog::DeleteProfile => {
                    ui.heading(l.t("Eliminar perfil", "Delete profile"));
                    ui.label(format!("“{}”", self.data.profile().name));
                }
                Dialog::Reset => {
                    ui.heading(l.t("Restablecer diseño", "Reset design"));
                    if self.data.design().id <= crate::model::LAST_FACTORY_ID {
                        ui.label(l.t(
                            "Se recuperarán las capas y efectos originales. Puedes \
                     deshacer este cambio.",
                            "Restore the original layers and effects. You can undo this change.",
                        ));
                    } else {
                        ui.label(l.t(
                            "La mira se sustituirá por una cruz básica. Puedes deshacer \
                     este cambio.",
                            "Replace this reticle with a basic cross. You can undo this change.",
                        ));
                    }
                }
                Dialog::Factory => {
                    ui.heading(l.t("Restablecer Vértice", "Reset Vértice"));
                    ui.label(l.t(
                        "Se sustituirán los diseños, perfiles y ajustes actuales. Se \
                     guardará una copia local antes del cambio.",
                        "Replace all designs, profiles and settings. A local backup \
                     will be saved first.",
                    ));
                }
                Dialog::Restore(data) => {
                    ui.heading(l.t("Restaurar copia", "Restore backup"));
                    ui.label(format!(
                        "{} {}   ·   {} {}",
                        data.library.len(),
                        l.t("miras", "reticles"),
                        data.profiles.len(),
                        l.t("perfiles", "profiles")
                    ));
                    ui.label(l.t(
                        "Se guardará la configuración actual antes de sustituir la \
                     biblioteca y las preferencias. La mira empezará oculta.",
                        "A local backup will be saved before replacing your library \
                     and preferences. The reticle will start hidden.",
                    ));
                }
                Dialog::Help => {
                    ui.heading(l.t("Primeros pasos", "Quick guide"));
                    ui.label(l.t(
                        "En Biblioteca, pulsa una tarjeta para usarla con el perfil \
                     actual. Una doble pulsación abre el diseñador.",
                        "In Library, select a card to use it with your profile. \
                     Double-click to open Designer.",
                    ));
                    ui.label(l.t(
                        "Arrastra una capa en el diseñador para moverla. Usa Ctrl + \
                     Z y Ctrl + Y para deshacer y rehacer.",
                        "Drag a layer in Designer to move it. Use Ctrl + Z and Ctrl \
                     + Y to undo and redo.",
                    ));
                    ui.label(l.t(
                        "En Overlay, selecciona una pantalla o el centro de la \
                     ventana activa. Activa la mira y minimiza Vértice.",
                        "In Overlay, select a display or the active window center. \
                     Enable the reticle and minimize Vértice.",
                    ));
                    for id in [0, 3, 5] {
                        ui.horizontal(|ui| {
                            ui.colored_label(p.accent, self.data.prefs.shortcuts[id].label());
                            ui.label(l.command(id));
                        });
                    }
                    ui.label(l.t(
                        "Ctrl + 1 a 6 cambia de sección. Tab y Mayús + Tab recorren \
                     los controles. Los cambios se guardan automáticamente.",
                        "Ctrl + 1 to 6 switches sections. Tab and Shift + Tab move \
                     through controls. Changes save automatically.",
                    ));
                    if ui.button(l.t("Entendido", "Got it")).clicked() {
                        self.data.prefs.tutorial = false;
                        cancel = true
                    }
                    return;
                }
            }
            ui.add_space(7.);
            ui.horizontal(|ui| {
                let color = if destructive { p.danger } else { p.accent };
                if ui
                    .add_enabled(
                        valid,
                        Button::new(heavy(l.t("Confirmar", "Confirm"), 14.).color(p.on_accent))
                            .fill(color),
                    )
                    .clicked()
                {
                    accept = true
                }
                if ui.button(l.t("Cancelar", "Cancel")).clicked() {
                    cancel = true
                }
            });
        });
        if accept {
            match dialog {
                Dialog::Name(action, name) => self.apply_name(action, &name),
                Dialog::DeleteDesign => self.data.remove(self.data.design().id),
                Dialog::DeleteProfile => {
                    self.data.profiles.remove(self.data.current);
                    self.data.current = self.data.current.min(self.data.profiles.len() - 1);
                }
                Dialog::Factory => self.tasks.push(Task::Reset),
                Dialog::Reset => {
                    let d = self.data.design_mut();
                    let original = crate::presets::collection()
                        .into_iter()
                        .find(|item| item.id == d.id);
                    if let Some(original) = original {
                        d.layers = original.layers;
                        d.style = original.style;
                    } else {
                        d.layers = vec![Layer::default()];
                        d.style = Default::default();
                    }
                    self.selected = 0;
                }
                Dialog::Restore(settings) => self.tasks.push(Task::Restore(settings)),
                Dialog::Help => {}
            }
        } else if !cancel && !modal.should_close() {
            self.dialog = Some(dialog)
        }
    }
}
