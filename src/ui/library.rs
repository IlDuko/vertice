use super::*;
use crate::model::MAX_LAYERS;

impl Studio {
    pub(super) fn library(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let compact = r.width() < 810.;
        let end = r.width();
        let search_width = (end - 444.).clamp(150., 400.);
        let field = area(r, 0., 1., search_width, 37.);
        let mut filter = child(ui, "filter", field);
        filter.add_sized(
            [field.width() - 1., 34.],
            TextEdit::singleline(&mut self.search)
                .hint_text(l.t("Buscar por nombre o etiqueta", "Find by name or tag"))
                .char_limit(128),
        );
        if mini(
            ui,
            "stars",
            area(r, search_width + 10., 1., 34., 34.),
            p,
            if self.stars { SAVED } else { STAR },
            l.t("Solo favoritas", "Favorites only"),
            self.stars,
        ) {
            self.stars = !self.stars;
        }
        let mut menu = child(ui, "import", area(r, end - 360., 0., 242., 40.));
        menu.horizontal(|ui| {
            self.import_menu(ui, l);
            self.export_menu(ui, l);
        });
        if button(
            ui,
            "create",
            area(r, end - 116., 0., 116., 36.),
            p,
            ADD,
            l.t("Nueva", "New"),
            true,
        )
        .clicked()
        {
            self.name_action(NameAction::Create);
        }
        let mut categories = child(
            ui,
            "cats",
            area(r, 0., 49., end, if compact { 76. } else { 42. }),
        );
        categories.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.category, None, l.t("Todas", "All"));
            for cat in Category::ALL {
                ui.selectable_value(&mut self.category, Some(cat), l.category(cat));
            }
        });
        let top = if compact { 128. } else { 98. };
        let scroll = area(r, 0., top, end, r.height() - top - 72.);
        let mut grid = child(ui, "tiles", scroll);
        let search = self.search.trim().to_lowercase();
        let matches: Vec<usize> = self
            .data
            .library
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                (!self.stars || d.favorite)
                    && self.category.is_none_or(|cat| d.category == cat)
                    && (search.is_empty()
                        || d.name.to_lowercase().contains(&search)
                        || d.tags.to_lowercase().contains(&search))
            })
            .map(|(i, _)| i)
            .collect();
        let n = (scroll.width() / 152.).floor().max(3.) as usize;
        if matches.is_empty() {
            grid.add_space(24.);
            grid.vertical_centered(|ui| {
                ui.heading(l.t("Sin coincidencias", "No matches"));
                if ui.button(l.t("Limpiar filtros", "Clear filters")).clicked() {
                    self.search.clear();
                    self.category = None;
                    self.stars = false;
                }
            });
        } else {
            ScrollArea::vertical()
                .id_salt("gallery")
                .auto_shrink([false, false])
                .show_rows(&mut grid, 148., matches.len().div_ceil(n), |ui, rows| {
                    let w = (ui.available_width() - 10. - (n - 1) as f32 * 12.) / n as f32;
                    for row in rows {
                        let (line, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 148.), Sense::hover());
                        for (col, &i) in matches.iter().skip(row * n).take(n).enumerate() {
                            self.tile(ui, area(line, col as f32 * (w + 12.), 2., w, 144.), i, p, l);
                        }
                    }
                });
        }
        let footer = area(r, 0., r.height() - 59., end, 59.);
        panel(ui, footer, p);
        let name = self.data.design().name.clone();
        let status = if compact {
            name
        } else {
            format!(
                "{}    ·    {} {}",
                name,
                matches.len(),
                l.t("miras", "reticles")
            )
        };
        ellipsis(
            ui,
            area(footer, 19., 0., end - 355., 59.),
            &status,
            bold(16.),
            p.text,
        );
        let x = end - 324.;
        if mini(
            ui,
            "rename",
            area(footer, x, 12., 36., 35.),
            p,
            EDIT,
            l.t("Renombrar", "Rename"),
            false,
        ) {
            self.name_action(NameAction::Rename)
        }
        if mini(
            ui,
            "copy",
            area(footer, x + 43., 12., 36., 35.),
            p,
            COPY,
            l.t("Duplicar", "Duplicate"),
            false,
        ) {
            self.name_action(NameAction::Duplicate)
        }
        if mini(
            ui,
            "delete",
            area(footer, x + 86., 12., 36., 35.),
            p,
            BIN,
            l.t("Eliminar", "Delete"),
            false,
        ) {
            if self.data.library.len() > 1 {
                self.dialog = Some(Dialog::DeleteDesign)
            } else {
                self.notify(
                    l.t("Conserva al menos una mira", "Keep at least one reticle"),
                    true,
                )
            }
        }
        if button(
            ui,
            "designer",
            area(footer, end - 178., 11., 165., 37.),
            p,
            PEN,
            l.t("Editar mira", "Edit reticle"),
            false,
        )
        .clicked()
        {
            self.page = Page::Editor;
        }
    }
    pub(super) fn import_menu(&mut self, ui: &mut Ui, l: Lang) {
        ui.menu_button(l.t("Importar", "Import"), |ui| {
            if ui.button(l.t("Diseño JSON", "JSON design")).clicked() {
                self.tasks.push(Task::File(FileAction::OpenDesign));
                ui.close();
            }
            if ui
                .add_enabled(
                    self.data.design().layers.len() < MAX_LAYERS,
                    Button::new(l.t("Capa PNG, SVG o WebP", "PNG, SVG or WebP layer")),
                )
                .clicked()
            {
                self.tasks.push(Task::File(FileAction::OpenImage));
                ui.close();
            }
            if ui
                .button(l.t("Código del portapapeles", "Code from clipboard"))
                .clicked()
            {
                self.tasks.push(Task::Paste);
                ui.close();
            }
        });
    }
    pub(super) fn export_menu(&mut self, ui: &mut Ui, l: Lang) {
        ui.menu_button(l.t("Exportar", "Export"), |ui| {
            for (label, action) in [
                (l.t("Diseño JSON", "JSON design"), FileAction::SaveDesign),
                (l.t("PNG transparente", "Transparent PNG"), FileAction::Png),
                ("SVG", FileAction::Svg),
            ] {
                if ui.button(label).clicked() {
                    self.tasks.push(Task::File(action));
                    ui.close();
                }
            }
            if ui.button(l.t("Copiar código", "Copy code")).clicked() {
                self.tasks.push(Task::Copy);
                ui.close();
            }
        });
    }
}
