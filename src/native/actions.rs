use super::shell;
use crate::{
    assets,
    model::MAX_LAYERS,
    render,
    storage::{self, MAX_FILE, Package},
    ui::{FileAction, Studio},
};
use windows::Win32::Foundation::HWND;

pub fn transfer(studio: &mut Studio, hwnd: HWND, action: FileAction) -> Result<(), String> {
    use FileAction::*;
    let (ext, name) = match action {
        OpenImage => ("image", ""),
        OpenDesign | OpenProfile | OpenBackup => ("json", ""),
        PickExe => ("exe", ""),
        SaveDesign => ("json", "Vertice-design.json"),
        SaveProfile => ("json", "Vertice-profile.json"),
        SaveBackup => ("json", "Vertice-backup.json"),
        Png => ("png", "Vertice.png"),
        Svg => ("svg", "Vertice.svg"),
    };
    let save = !name.is_empty();
    let Some(path) = shell::file(hwnd, save, ext, name)? else {
        return Ok(());
    };
    let l = studio.lang();
    let settings = &mut studio.data;
    let design = settings.design();
    match action {
        OpenImage => {
            if design.layers.len() >= MAX_LAYERS {
                return Err(l.t("Máximo de 32 capas", "Limit of 32 layers").into());
            }
            let layer = assets::import(&path)?;
            let mut check = settings.clone();
            check.design_mut().layers.push(layer.clone());
            storage::serialized(&check)?;
            studio.image_layer(layer);
        }
        OpenDesign | OpenProfile => {
            let packaged = Package::from_json(&storage::limited(&path, MAX_FILE)?)?;
            if packaged.profile.is_some() != matches!(action, OpenProfile) {
                return Err(l
                    .t(
                        "Elige un archivo del tipo solicitado, mira o perfil",
                        "Choose the requested file type, design or profile",
                    )
                    .into());
            }
            packaged.install(settings)?;
            studio.changed_design();
        }
        OpenBackup => {
            let candidate = storage::parse(&storage::limited(&path, MAX_FILE)?)?;
            studio.restore_dialog(candidate);
            return Ok(());
        }
        PickExe => {
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
            {
                return Err("Windows .exe".into());
            }
            let process = path
                .file_name()
                .and_then(|s| s.to_str())
                .filter(|s| s.len() <= 256)
                .ok_or("Windows .exe")?;
            settings.profile_mut().process = process.into();
        }
        SaveBackup => storage::atomic(&path, &storage::serialized(settings)?)?,
        SaveDesign | SaveProfile => {
            let profile = matches!(action, SaveProfile).then(|| settings.profile());
            storage::atomic(&path, &Package::new(design, profile).json()?)?;
        }
        Png => {
            let image = studio.renderer.draw(design, 1., 0., false)?;
            storage::atomic(&path, &assets::png(&assets::straight(&image))?)?;
        }
        Svg => storage::atomic(&path, render::svg(design)?.as_bytes())?,
    }
    studio.notify(
        if save {
            l.t("Archivo guardado", "File saved")
        } else {
            l.t("Archivo importado", "File imported")
        },
        false,
    );
    Ok(())
}
