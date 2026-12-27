use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::Arc};

pub type Rgba = [u8; 4];
pub const MINT: Rgba = [80, 255, 196, 255];
pub const WHITE: Rgba = [250, 252, 255, 255];
pub const MAX_LAYERS: usize = 32;
pub const SCHEMA: u32 = 1;
// Los ID de fábrica no se vuelven a asignar si se elimina un diseño.
pub const LAST_FACTORY_ID: u64 = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Minimal,
    Classic,
    Future,
    Dot,
    Circle,
    Bold,
    Custom,
}

impl Category {
    pub const ALL: [Self; 7] = [
        Self::Minimal,
        Self::Classic,
        Self::Future,
        Self::Dot,
        Self::Circle,
        Self::Bold,
        Self::Custom,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Cross,
    Dot,
    Ring,
    Square,
    Diamond,
    Chevron,
    Image,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Arm {
    pub enabled: bool,
    pub length: f32,
    pub width: f32,
    pub gap: f32,
    pub shift: f32,
    pub color: Rgba,
}

impl Default for Arm {
    fn default() -> Self {
        Self {
            enabled: true,
            length: 7.,
            width: 2.,
            gap: 4.,
            shift: 0.,
            color: MINT,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    pub shape: Shape,
    pub visible: bool,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub color: Rgba,
    pub radius: f32,
    pub width: f32,
    pub fill: bool,
    pub linked: bool,
    pub arms: [Arm; 4],
    /// Copia PNG autocontenida. Los duplicados e historial comparten los bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Arc<str>>,
    pub tint: bool,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            shape: Shape::Cross,
            visible: true,
            x: 0.,
            y: 0.,
            angle: 0.,
            color: MINT,
            radius: 9.,
            width: 2.,
            fill: false,
            linked: true,
            arms: [Arm::default(); 4],
            image: None,
            tint: false,
        }
    }
}

impl Layer {
    pub fn new(shape: Shape, color: Rgba, radius: f32, width: f32) -> Self {
        let arm = Arm {
            color,
            length: radius.min(96.),
            width,
            ..Default::default()
        };
        Self {
            shape,
            color,
            radius,
            width,
            arms: [arm; 4],
            ..Default::default()
        }
    }
    pub fn link_from(&mut self, index: usize) {
        let template = self.arms[index];
        self.color = template.color;
        for arm in &mut self.arms {
            *arm = Arm {
                enabled: arm.enabled,
                ..template
            };
        }
    }
    fn valid(&self) -> bool {
        (-128.0..=128.).contains(&self.x)
            && (-128.0..=128.).contains(&self.y)
            && (-360.0..=360.).contains(&self.angle)
            && (0.5..=128.).contains(&self.radius)
            && (0.5..=24.).contains(&self.width)
            && self.arms.iter().all(|a| {
                (0.5..=96.).contains(&a.length)
                    && (0.5..=24.).contains(&a.width)
                    && (0.0..=96.).contains(&a.gap)
                    && (-96.0..=96.).contains(&a.shift)
            })
            && (self.shape == Shape::Image) == self.image.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    Still,
    Pulse,
    Spin,
    Breathe,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub scale: f32,
    pub rotation: f32,
    pub opacity: u8,
    pub outline: f32,
    pub edge: Rgba,
    pub glow: f32,
    pub shadow: f32,
    pub smooth: bool,
    pub snap: bool,
    pub motion: Motion,
    pub speed: f32,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            scale: 1.,
            rotation: 0.,
            opacity: 255,
            outline: 1.,
            edge: [5, 10, 18, 210],
            glow: 0.,
            shadow: 0.,
            smooth: true,
            snap: true,
            motion: Motion::Still,
            speed: 1.,
        }
    }
}

// Una entrada inválida debe fallar al encontrar la capa 33. Evita reservar
// memoria para una lista arbitraria de objetos antes de validarla.
fn deserialize_layers<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Vec<Layer>, D::Error> {
    use serde::de::{Error, SeqAccess, Visitor};
    struct Layers;
    impl<'de> Visitor<'de> for Layers {
        type Value = Vec<Layer>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("1..=32 layers")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut layers = Vec::new();
            while let Some(layer) = seq.next_element()? {
                if layers.len() == MAX_LAYERS {
                    return Err(A::Error::invalid_length(MAX_LAYERS + 1, &self));
                }
                layers.push(layer);
            }
            if layers.is_empty() {
                return Err(A::Error::invalid_length(0, &self));
            }
            Ok(layers)
        }
    }
    de.deserialize_seq(Layers)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Design {
    pub id: u64,
    pub name: String,
    pub category: Category,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub tags: String,
    #[serde(deserialize_with = "deserialize_layers")]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub style: Style,
}

impl Design {
    pub fn new(id: u64, name: &str, category: Category, layers: Vec<Layer>) -> Self {
        Self {
            id,
            name: name.to_owned(),
            category,
            favorite: false,
            tags: String::new(),
            layers,
            style: Style::default(),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let s = &self.style;
        if self.id == 0
            || !valid_name(&self.name)
            || self.tags.chars().count() > 160
            || self.tags.chars().any(char::is_control)
            || self.layers.is_empty()
            || self.layers.len() > MAX_LAYERS
            || !self.layers.iter().all(Layer::valid)
            || !(0.25..=4.).contains(&s.scale)
            || !(-360.0..=360.).contains(&s.rotation)
            || !(0.0..=10.).contains(&s.outline)
            || !(0.0..=16.).contains(&s.glow)
            || !(0.0..=16.).contains(&s.shadow)
            || !(0.1..=5.).contains(&s.speed)
        {
            return Err("Diseño o valores inválidos / Invalid design or values".into());
        }
        for asset in self.layers.iter().filter_map(|l| l.image.as_deref()) {
            crate::assets::decode_asset(asset)?;
        }
        Ok(())
    }
}

pub fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub process: String,
    pub design: u64,
    pub display: String,
    pub x: i32,
    pub y: i32,
    pub scale: f32,
    pub follow_window: bool,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "General".into(),
            process: String::new(),
            design: 1,
            display: String::new(),
            x: 0,
            y: 0,
            scale: 1.,
            follow_window: false,
        }
    }
}
impl Profile {
    pub fn valid(&self) -> bool {
        valid_name(&self.name)
            && self.process.len() <= 256
            && self.display.len() <= 128
            && !self
                .process
                .chars()
                .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
            && !self.display.chars().any(char::is_control)
            && (-32768..=32768).contains(&self.x)
            && (-32768..=32768).contains(&self.y)
            && (0.25..=4.).contains(&self.scale)
    }
    pub fn center(&mut self) {
        self.x = 0;
        self.y = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: u8,
}
pub const COMMANDS: usize = 6;
impl Shortcut {
    pub fn defaults() -> [Self; COMMANDS] {
        [0x75, 0x76, 0x77, 0x78, 0x79, 0x7a].map(|key| Self {
            ctrl: true,
            alt: false,
            shift: true,
            key,
        })
    }
    pub fn label(self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".into())
        }
        if self.alt {
            parts.push("Alt".into())
        }
        if self.shift {
            parts.push("Shift".into())
        }
        parts.push(if self.key >= 112 {
            format!("F{}", self.key - 111)
        } else {
            (self.key as char).to_string()
        });
        parts.join(" + ")
    }
    pub fn valid(self) -> bool {
        (112..=122).contains(&self.key)
            || ((self.ctrl || self.alt)
                && (self.key.is_ascii_digit() || self.key.is_ascii_uppercase()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Performance {
    Auto,
    Eco,
    Fast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Visibility {
    Always,
    HoldRight,
    HideRight,
    HoldLeftTrigger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub active: bool,
    pub english: bool,
    pub light: bool,
    pub accent: [u8; 3],
    pub reduced: bool,
    pub tray: bool,
    pub auto: bool,
    pub tutorial: bool,
    pub perf: Performance,
    pub visibility: Visibility,
    pub shortcuts: [Shortcut; COMMANDS],
    pub background: usize,
    pub zoom: f32,
    pub grid: bool,
    pub guides: bool,
    pub grid_snap: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            active: false,
            english: false,
            light: false,
            accent: [102, 243, 191],
            reduced: false,
            tray: true,
            auto: false,
            tutorial: true,
            perf: Performance::Auto,
            visibility: Visibility::Always,
            shortcuts: Shortcut::defaults(),
            background: 0,
            zoom: 3.,
            grid: false,
            guides: false,
            grid_snap: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub version: u32,
    pub library: Vec<Design>,
    pub profiles: Vec<Profile>,
    pub current: usize,
    #[serde(default)]
    pub prefs: Preferences,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SCHEMA,
            library: crate::presets::collection(),
            profiles: vec![Profile::default()],
            current: 0,
            prefs: Preferences::default(),
        }
    }
}
impl Settings {
    pub fn profile(&self) -> &Profile {
        &self.profiles[self.current]
    }
    pub fn profile_mut(&mut self) -> &mut Profile {
        &mut self.profiles[self.current]
    }
    pub fn design_index(&self) -> usize {
        self.library
            .iter()
            .position(|d| d.id == self.profile().design)
            .unwrap_or(0)
    }
    pub fn design(&self) -> &Design {
        &self.library[self.design_index()]
    }
    pub fn design_mut(&mut self) -> &mut Design {
        let index = self.design_index();
        &mut self.library[index]
    }
    pub fn add(&mut self, mut design: Design) {
        let mut id = self
            .library
            .iter()
            .map(|d| d.id)
            .max()
            .unwrap_or(0)
            .max(LAST_FACTORY_ID)
            .saturating_add(1);
        if id == u64::MAX {
            id = ((LAST_FACTORY_ID + 1)..)
                .find(|id| self.library.iter().all(|d| d.id != *id))
                .unwrap();
        }
        design.id = id;
        self.library.push(design);
        self.profile_mut().design = id;
    }
    pub fn remove(&mut self, id: u64) {
        if self.library.len() <= 1 {
            return;
        }
        self.library.retain(|d| d.id != id);
        for profile in &mut self.profiles {
            if profile.design == id {
                profile.design = self.library[0].id;
            }
        }
    }
    pub fn match_process(&mut self, process: &str) {
        if self.prefs.auto
            && !process.is_empty()
            && let Some(index) = self
                .profiles
                .iter()
                .position(|p| p.process.trim().eq_ignore_ascii_case(process))
        {
            self.current = index;
        }
    }
    pub fn shortcut(&mut self, index: usize) {
        match index {
            0 => self.prefs.active = !self.prefs.active,
            1 => self.prefs.active = false,
            2 => self.current = (self.current + 1) % self.profiles.len(),
            3 => self.profile_mut().center(),
            4 => {
                self.profile_mut().design =
                    self.library[(self.design_index() + 1) % self.library.len()].id
            }
            5 => {
                self.prefs.active = false;
                self.prefs.auto = false;
            }
            _ => {}
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != SCHEMA {
            return Err("Versión incompatible / Unsupported version".into());
        }
        let ids: HashSet<_> = self.library.iter().map(|d| d.id).collect();
        if ids.is_empty()
            || ids.len() != self.library.len()
            || self.current >= self.profiles.len()
            || self
                .profiles
                .iter()
                .any(|p| !p.valid() || !ids.contains(&p.design))
            || self.prefs.background >= 4
            || !(1.0..=16.).contains(&self.prefs.zoom)
            || self.prefs.shortcuts.iter().any(|s| !s.valid())
            || self.prefs.shortcuts.iter().collect::<HashSet<_>>().len() != COMMANDS
        {
            return Err("Configuración inválida / Invalid configuration".into());
        }
        for design in &self.library {
            design.validate()?;
        }
        Ok(())
    }
}
