use crate::model::Profile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}
impl Bounds {
    pub fn center(&self, profile: &Profile) -> (i32, i32) {
        (
            self.left + self.width / 2 + profile.x,
            self.top + self.height / 2 + profile.y,
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Display {
    pub name: String,
    pub area: Bounds,
    pub primary: bool,
    pub dpi: u32,
    pub hz: u32,
}
impl Display {
    pub fn label(&self) -> String {
        format!(
            "{}  ·  {} × {}  ·  {} Hz  ·  {} %",
            self.name.trim_start_matches(r"\\.\"),
            self.area.width,
            self.area.height,
            self.hz,
            (self.dpi * 100 + 48) / 96
        )
    }
}

pub fn target(profile: &Profile, displays: &[Display], window: Option<Bounds>) -> Option<Bounds> {
    if profile.follow_window && window.is_some() {
        return window;
    }
    displays
        .iter()
        .find(|d| d.name == profile.display)
        .or_else(|| displays.iter().find(|d| d.primary))
        .or_else(|| displays.first())
        .map(|d| d.area)
}

/// El lienzo puede quedar fuera de todos los monitores al desconectar uno
/// o restaurar un perfil con un desplazamiento de otra configuración.
pub fn intersects(displays: &[Display], center: (i32, i32), side: u32) -> bool {
    let half = i64::from(side) / 2;
    let (x, y) = (i64::from(center.0), i64::from(center.1));
    displays.iter().any(|d| {
        let area = d.area;
        let (left, top) = (i64::from(area.left), i64::from(area.top));
        x + half > left
            && y + half > top
            && x - half < left + i64::from(area.width)
            && y - half < top + i64::from(area.height)
    })
}
