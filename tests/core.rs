use image::{ImageFormat, RgbaImage};
use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
use vertice::{
    assets,
    model::*,
    placement::*,
    presets,
    render::{self, Renderer},
    storage::{self, Package},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "vertice-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn basic(layer: Layer) -> Design {
    let mut d = Design::new(1, "Test", Category::Custom, vec![layer]);
    d.style.outline = 0.;
    d
}

#[test]
fn all_presets_render_distinct_transparent_graphics() {
    let set = presets::collection();
    let mut renderer = Renderer::default();
    let mut distinct = HashSet::new();
    let mut names = HashSet::new();
    for category in Category::ALL[..6].iter() {
        assert!(set.iter().filter(|v| v.category == *category).count() >= 5);
    }
    for design in set {
        design.validate().unwrap();
        assert!(names.insert(design.name.clone()));
        let pm = renderer.draw(&design, 1., 0., false).unwrap();
        assert!(
            pm.data()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
        );
        assert!(
            pm.pixels().iter().any(|p| p.alpha() > 90),
            "{}",
            design.name
        );
        assert!(
            pm.pixels()[..pm.width() as usize]
                .iter()
                .all(|c| c.alpha() == 0)
        );
        assert!(distinct.insert(pm.take()), "{}", design.name);
    }
    assert!(distinct.len() >= 30);
}

#[test]
fn arms_have_precise_pixel_bounds_and_gap() {
    let mut d = basic(Layer::default());
    d.style.smooth = false;
    let pm = Renderer::default().draw(&d, 1., 0., false).unwrap();
    let n = pm.width() as i32;
    for y in 0..n {
        for x in 0..n {
            let a = (x as f32 + 0.5 - n as f32 / 2.).abs();
            let b = (y as f32 + 0.5 - n as f32 / 2.).abs();
            let expected =
                (a < 1. && (4.0..11.).contains(&b)) || (b < 1. && (4.0..11.).contains(&a));
            assert_eq!(pm.pixel(x as u32, y as u32).unwrap().alpha() > 0, expected);
        }
    }
}
#[test]
fn independent_arms_respect_enabled_state_and_linking() {
    let mut l = Layer::default();
    l.arms[0].enabled = false;
    l.arms[2].width = 4.;
    l.arms[2].color = WHITE;
    l.link_from(2);
    assert!(!l.arms[0].enabled);
    assert!(l.arms.iter().all(|a| a.color == WHITE && a.width == 4.));
    let pm = Renderer::default().draw(&basic(l), 1., 0., false).unwrap();
    let c = pm.width() / 2;
    assert_eq!(pm.pixel(c, c - 6).unwrap().alpha(), 0);
    assert_eq!(pm.pixel(c, c + 6).unwrap().alpha(), 255);
}

#[test]
fn outline_shadow_glow_rotation_and_motion_affect_pixels() {
    let original = presets::collection()[2].clone();
    let mut renderer = Renderer::default();
    let base = renderer.draw(&original, 1., 0., false).unwrap();
    for i in 0..12 {
        let mut d = original.clone();
        match i {
            0 => d.style.outline = 3.,
            1 => d.style.shadow = 3.,
            2 => d.style.glow = 5.,
            3 => d.style.rotation = 30.,
            4 => d.style.opacity = 90,
            5 => d.style.scale = 1.8,
            6 => d.style.smooth = false,
            7 => d.layers[0].visible = false,
            8 => d.layers[1].x = 4.,
            9 => d.style.motion = Motion::Pulse,
            10 => d.style.motion = Motion::Spin,
            _ => d.style.motion = Motion::Breathe,
        }
        let after = renderer.draw(&d, 1., 0.25, true).unwrap();
        assert_ne!(base.data(), after.data(), "variant {i}");
        if i >= 9 {
            assert_eq!(
                renderer.draw(&d, 1., 0.25, false).unwrap().data(),
                base.data()
            );
        }
    }
}

#[test]
fn circle_can_be_filled_or_hollow() {
    let mut d = basic(Layer::new(Shape::Ring, WHITE, 8., 2.));
    let mut renderer = Renderer::default();
    for (fill, expected) in [(false, 0), (true, 255)] {
        d.layers[0].fill = fill;
        let pm = renderer.draw(&d, 1., 0., false).unwrap();
        let c = pm.width() / 2;
        assert_eq!(pm.pixel(c, c).unwrap().alpha(), expected);
    }
}

#[test]
fn extreme_designs_are_bounded() {
    let mut d = basic(Layer::default());
    d.style.scale = 4.;
    d.style.glow = 16.;
    d.style.shadow = 16.;
    d.style.outline = 10.;
    d.layers[0].x = 128.;
    d.layers[0].y = 128.;
    d.layers[0].arms[0].length = 96.;
    d.validate().unwrap();
    let pm = Renderer::default().draw(&d, 4., 0., false).unwrap();
    assert!(pm.width() <= 1024 && pm.height() <= 1024);
}

#[test]
fn profile_selection_is_explicit_and_case_insensitive() {
    let mut s = Settings::default();
    s.profiles.push(Profile {
        process: "Game.EXE".into(),
        name: "B".into(),
        design: 2,
        ..Default::default()
    });
    s.match_process("game.exe");
    assert_eq!(s.current, 0);
    s.prefs.auto = true;
    s.match_process("game.exe");
    assert_eq!(s.current, 1);
    s.match_process("other.exe");
    assert_eq!(s.current, 1);
    s.shortcut(0);
    assert!(s.prefs.active);
    s.shortcut(3);
    assert_eq!(s.profile().x, 0);
    s.shortcut(4);
    assert_eq!(s.profile().design, 3);
    s.shortcut(2);
    assert_eq!(s.current, 0);
    s.shortcut(5);
    assert!(!s.prefs.active && !s.prefs.auto);
}

#[test]
fn multiple_displays_keep_physical_center_and_fallback() {
    let display = |left, top, width, height, dpi, name: &str, primary| Display {
        area: Bounds {
            left,
            top,
            width,
            height,
        },
        dpi,
        hz: 144,
        name: name.into(),
        primary,
    };
    let screens = [
        display(-3440, -150, 3440, 1440, 144, "B", false),
        display(0, 0, 3840, 2160, 192, "A", true),
    ];
    let mut p = Profile {
        x: 3,
        y: -2,
        display: "B".into(),
        ..Default::default()
    };
    assert_eq!(target(&p, &screens, None).unwrap().center(&p), (-1717, 568));
    assert_eq!(
        target(&p, &screens[1..], None).unwrap().center(&p),
        (1923, 1078)
    );
    p.follow_window = true;
    let area = Bounds {
        left: 20,
        top: 11,
        width: 801,
        height: 601,
    };
    assert_eq!(
        target(&p, &screens, Some(area)).unwrap().center(&p),
        (423, 309)
    );
    assert_eq!(target(&p, &[], None), None);
}
#[test]
fn design_and_complete_profile_roundtrip_without_id_collision() {
    let mut s = Settings::default();
    s.profile_mut().x = -31;
    s.profile_mut().scale = 1.5;
    let old = s.profile().clone();
    let package = Package::new(s.design(), Some(&old));
    let bytes = package.json().unwrap();
    Package::from_json(&bytes).unwrap().install(&mut s).unwrap();
    assert_eq!(s.current, 1);
    assert_eq!(s.profiles[0], old);
    assert_eq!(s.profile().x, -31);
    assert_eq!(s.profile().scale, 1.5);
    assert_ne!(s.profile().design, old.design);
    let code = Package::new(s.design(), None).code().unwrap();
    assert_eq!(Package::from_code(&code).unwrap().design, *s.design());
    s.remove(old.design);
    s.validate().unwrap();
    assert_eq!(
        storage::parse(&storage::serialized(&s).unwrap()).unwrap(),
        s
    );
}

#[test]
fn reject_damaged_files_unknown_versions_and_invalid_bounds() {
    let mut s = Settings::default();
    for input in [br#"{"version":1}"#.as_slice(), b"not json", b""] {
        assert!(storage::parse(input).is_err());
    }
    s.version = 99;
    assert!(s.validate().is_err());
    s.version = SCHEMA;
    s.prefs.shortcuts[0] = s.prefs.shortcuts[1];
    assert!(s.validate().is_err());
    s.prefs.shortcuts = Shortcut::defaults();
    s.profile_mut().design = 90000;
    assert!(s.validate().is_err());
    s.profile_mut().design = 1;
    s.design_mut().layers[0].arms[0].gap = -1.;
    assert!(s.validate().is_err());
    s.design_mut().layers.clear();
    assert!(s.validate().is_err());
    for code in ["VTX1-Broken", "VTX0-", "", "}}"] {
        assert!(Package::from_code(code).is_err());
    }
}

#[test]
fn import_png_webp_and_svg_is_self_contained() {
    let dir = Scratch::new();
    let img = RgbaImage::from_pixel(48, 24, image::Rgba([23, 160, 100, 128]));
    for (ext, format) in [("webp", ImageFormat::WebP), ("png", ImageFormat::Png)] {
        let path = dir.0.join(format!("a.{ext}"));
        img.save_with_format(&path, format).unwrap();
        let mut layer = assets::import(&path).unwrap();
        fs::remove_file(path).unwrap();
        layer.tint = true;
        layer.color = [255, 0, 0, 200];
        layer.angle = 35.;
        let d = basic(layer);
        let encoded = Package::new(&d, None).code().unwrap();
        let d = Package::from_code(&encoded).unwrap().design;
        let pm = Renderer::default().draw(&d, 1., 0., false).unwrap();
        assert!(
            pm.pixels()
                .iter()
                .any(|c| c.red() > 80 && c.green() == 0 && c.alpha() <= 102)
        );
        assert!(render::svg(&d).is_err());
        let png = assets::png(&assets::straight(&pm)).unwrap();
        assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Png);
    }
    let path = dir.0.join("export.svg");
    for d in presets::collection() {
        storage::atomic(&path, render::svg(&d).unwrap().as_bytes()).unwrap();
        let layer = assets::import(&path).unwrap();
        assert_eq!(layer.shape, Shape::Image);
    }
}

#[test]
fn reject_external_svg_resources_and_fake_formats() {
    let dir = Scratch::new();
    let file = dir.0.join("item.svg");
    for svg in [
        "<svg><script/></svg>",
        "<svg><image href='file:///x'/></svg>",
        "<svg><use href='#loop'/></svg>",
        "<svg><rect onload='bad'/></svg>",
        "<svg><foreignObject/></svg>",
        "<!DOCTYPE svg><svg/>",
        "<svg/>",
    ] {
        fs::write(&file, svg).unwrap();
        assert!(assets::import(&file).is_err());
    }
    let file = dir.0.join("item.png");
    fs::write(&file, [1, 2, 3, 4]).unwrap();
    assert!(assets::import(&file).is_err());
    assert!(storage::limited(&file, 3).is_err());
    let mut layer = Layer::new(Shape::Image, WHITE, 10., 1.);
    assert!(basic(layer.clone()).validate().is_err());
    layer.image = Some("bad png".into());
    assert!(basic(layer).validate().is_err());
}

#[test]
fn atomic_writes_replace_without_leaving_temp_files() {
    let dir = Scratch::new();
    let file = dir.0.join("diseño.json");
    storage::atomic(&file, b"one").unwrap();
    storage::atomic(&file, b"two").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"two");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn shared_presets_keep_exact_pixels_and_metadata() {
    let mut renderer = Renderer::default();
    for mut design in presets::collection() {
        design.favorite = true;
        design.tags = "ámbito, círculo, 東京".to_owned();
        let encoded = Package::new(&design, None).code().unwrap();
        let imported = Package::from_code(&encoded).unwrap();
        assert_eq!(imported.design, design);
        assert!(imported.profile.is_none());
        let before = renderer.draw(&design, 1.25, 0.5, true).unwrap();
        let after = renderer.draw(&imported.design, 1.25, 0.5, true).unwrap();
        assert_eq!(before.data(), after.data());
        assert_eq!(
            render::svg(&design).unwrap(),
            render::svg(&imported.design).unwrap()
        );
    }
}

#[test]
fn normalized_image_preserves_aspect_alpha_and_original_after_tint() {
    let dir = Scratch::new();
    let path = dir.0.join("original.PNG");
    let picture = RgbaImage::from_pixel(1024, 128, image::Rgba([201, 19, 4, 170]));
    picture.save_with_format(&path, ImageFormat::Png).unwrap();
    let layer = assets::import(&path).unwrap();
    let data = assets::decode_asset(layer.image.as_ref().unwrap()).unwrap();
    assert_eq!(data.dimensions(), (512, 64));
    assert_eq!(data.get_pixel(250, 30).0, [201, 19, 4, 170]);
    let mut design = basic(layer);
    let mut renderer = Renderer::default();
    let original = renderer.draw(&design, 1., 0., false).unwrap();
    let idx = original.width() / 2;
    let center = original.pixel(idx, idx).unwrap();
    assert!(center.red() > center.green() && center.alpha() == 170);
    design.layers[0].color = [0, 255, 0, 255];
    design.layers[0].tint = true;
    let tinted = renderer.draw(&design, 1., 0., false).unwrap();
    let pixel = tinted.pixel(idx, idx).unwrap();
    assert_eq!((pixel.red(), pixel.green(), pixel.alpha()), (0, 170, 170));
    design.layers[0].tint = false;
    let restored = renderer.draw(&design, 1., 0., false).unwrap();
    assert_eq!(original.data(), restored.data());
    for (width, alpha) in [(2049, 255), (36, 0)] {
        let image = RgbaImage::from_pixel(width, 32, image::Rgba([70, 80, 90, alpha]));
        image.save_with_format(&path, ImageFormat::Png).unwrap();
        assert!(assets::import(&path).is_err());
    }
}

#[test]
fn share_limits_are_applied_to_expanded_json() {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;
    let package = Package::new(Settings::default().design(), None);
    let mut bytes = package.json().unwrap();
    // La misma mira válida con espacios finales justo a ambos lados del límite.
    for (length, ok) in [(4 * 1024 * 1024, true), (4 * 1024 * 1024 + 1, false)] {
        bytes.resize(length, b' ');
        let mut compressed = ZlibEncoder::new(Vec::new(), Compression::fast());
        compressed.write_all(&bytes).unwrap();
        let code = format!(
            "VTX1-{}",
            URL_SAFE_NO_PAD.encode(compressed.finish().unwrap())
        );
        assert_eq!(Package::from_code(&code).is_ok(), ok);
    }
}

#[test]
fn imported_profile_rejects_mismatches_and_keeps_current_library() {
    let mut settings = Settings::default();
    settings.profile_mut().name = "Perfil único".to_owned();
    let original = settings.clone();
    let export = Package::new(settings.design(), Some(settings.profile()));
    let bytes = export.json().unwrap();
    for choice in 0..5 {
        let mut candidate: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        match choice {
            0 => candidate["profile"]["design"] = 99.into(),
            1 => candidate["profile"]["scale"] = 4.25.into(),
            2 => candidate["version"] = 2.into(),
            3 => candidate["profile"]["process"] = "../demo.exe".into(),
            _ => candidate["profile"]["unknown"] = true.into(),
        }
        let parsed = Package::from_json(&serde_json::to_vec(&candidate).unwrap());
        assert!(parsed.is_err());
    }
    let decoded = Package::from_code(&export.code().unwrap()).unwrap();
    decoded.install(&mut settings).unwrap();
    assert_eq!(settings.library[..original.library.len()], original.library);
    assert_eq!(settings.profiles[0], original.profiles[0]);
    assert_eq!(settings.profile().name, "Perfil único");
    assert_eq!(settings.library.len(), original.library.len() + 1);
    settings.validate().unwrap();
}

#[test]
fn factory_ids_stay_reserved_and_overflow_falls_back_to_a_free_id() {
    let mut s = Settings::default();
    assert_eq!(s.library.len() as u64, LAST_FACTORY_ID);
    s.remove(LAST_FACTORY_ID);
    s.add(s.design().clone());
    assert!(s.design().id > LAST_FACTORY_ID);
    s.library.last_mut().unwrap().id = u64::MAX;
    s.profile_mut().design = u64::MAX;
    s.add(s.design().clone());
    assert_eq!(s.design().id, LAST_FACTORY_ID + 1);
    s.validate().unwrap();
}

#[test]
fn odd_sized_viewports_center_the_dot_on_the_correct_axis() {
    let d = basic(Layer::new(Shape::Dot, WHITE, 6., 1.));
    for (x_odd, y_odd) in [(false, false), (true, false), (false, true), (true, true)] {
        let pm = Renderer::default()
            .draw_positioned(&d, 1., 0., false, (x_odd, y_odd))
            .unwrap();
        let mut weighted = (0., 0., 0.);
        for y in 0..pm.height() {
            for x in 0..pm.width() {
                let a = pm.pixel(x, y).unwrap().alpha() as f32;
                weighted.0 += (x as f32 + 0.5) * a;
                weighted.1 += (y as f32 + 0.5) * a;
                weighted.2 += a;
            }
        }
        let c = pm.width() as f32 * 0.5;
        let expected = |odd| if odd { c + 0.5 } else { c };
        assert!((weighted.0 / weighted.2 - expected(x_odd)).abs() < 0.06);
        assert!((weighted.1 / weighted.2 - expected(y_odd)).abs() < 0.06);
    }
}

#[test]
fn odd_width_lines_align_and_layer_order_changes_compositing() {
    let mut l = Layer::default();
    for arm in &mut l.arms {
        arm.width = 3.;
    }
    let mut d = basic(l);
    let mut renderer = Renderer::default();
    let pm = renderer.draw(&d, 1., 0., false).unwrap();
    let c = pm.width() / 2;
    let mut columns = 0;
    for j in 0..pm.width() {
        assert_eq!(pm.pixel(j, c + 6), pm.pixel(j, c - 7));
        assert_eq!(pm.pixel(c + 6, j), pm.pixel(c - 7, j));
        if pm.pixel(j, c + 6).unwrap().alpha() == 255 {
            columns += 1;
        }
    }
    assert_eq!(columns, 3);
    d.layers = vec![
        Layer::new(Shape::Dot, [255, 0, 0, 255], 6., 1.),
        Layer::new(Shape::Dot, [0, 0, 255, 128], 6., 1.),
    ];
    let pm = renderer.draw(&d, 1., 0., false).unwrap();
    let c = pm.width() / 2;
    let middle = pm.pixel(c, c).unwrap();
    assert_eq!(
        (middle.red(), middle.blue(), middle.alpha()),
        (127, 128, 255)
    );
    d.layers.reverse();
    assert_eq!(
        renderer
            .draw(&d, 1., 0., false)
            .unwrap()
            .pixel(c, c)
            .unwrap()
            .red(),
        255
    );
    d.style.opacity = 0;
    assert!(
        renderer
            .draw(&d, 1., 0., false)
            .unwrap()
            .pixels()
            .iter()
            .all(|p| p.alpha() == 0)
    );
}

#[test]
fn arm_parameters_and_individual_transforms_affect_the_export() {
    let base = basic(Layer::default());
    let mut r = Renderer::default();
    let before = r.draw(&base, 1., 0., false).unwrap();
    for index in 0..4 {
        for variant in 0..7 {
            let mut d = base.clone();
            let arm = &mut d.layers[0].arms[index];
            match variant {
                0 => arm.enabled = false,
                1 => arm.length += 2.,
                2 => arm.width += 2.,
                3 => arm.gap += 2.,
                4 => arm.shift = -3.,
                5 => arm.color = [255, 0, 100, 220],
                _ => arm.color[3] = 0,
            }
            d.validate().unwrap();
            assert_ne!(r.draw(&d, 1., 0., false).unwrap().data(), before.data());
        }
    }
    for variant in 0..6 {
        let mut d = base.clone();
        match variant {
            0 => d.layers[0].angle = 23.,
            1 => d.layers[0].y = -5.,
            2 => d.layers[0].arms[0].width = 1.5,
            3 => {
                d.layers[0].x = 3.;
                d.layers[0].y = 6.;
            }
            4 => {
                d.style.snap = false;
                d.layers[0].arms[0].width = 1.5;
            }
            _ => {
                d.style.outline = 1.75;
                d.style.edge = [230, 0, 80, 183];
            }
        }
        d.validate().unwrap();
        let different = r.draw(&d, 1., 0., false).unwrap();
        if variant == 2 {
            assert_eq!(different.data(), before.data());
        } else {
            assert_ne!(different.data(), before.data());
        }
    }
}

#[test]
fn profiles_can_grow_and_shortcut_cycles_wrap_cleanly() {
    let mut s = Settings::default();
    for i in 1..5001 {
        s.profiles.push(Profile {
            name: format!("Perfil {i}"),
            process: format!("demo-{i}.exe"),
            x: i,
            y: -i,
            ..Default::default()
        });
    }
    s.prefs.auto = true;
    s.match_process("DEMO-5000.EXE");
    assert_eq!(s.current, 5000);
    s.shortcut(3);
    assert_eq!((s.profile().x, s.profile().y), (0, 0));
    s.shortcut(2);
    assert_eq!(s.current, 0);
    s.profile_mut().design = LAST_FACTORY_ID;
    s.shortcut(4);
    assert_eq!(s.profile().design, 1);
    s.shortcut(0);
    s.shortcut(1);
    assert!(!s.prefs.active && s.prefs.auto);
    s.shortcut(5);
    assert!(!s.prefs.active && !s.prefs.auto);
    assert_eq!(
        storage::parse(&storage::serialized(&s).unwrap()).unwrap(),
        s
    );
}

#[test]
fn rejects_invalid_fields_and_out_of_range_editor_data() {
    let initial = Settings::default();
    for case in 0..14 {
        let mut s = initial.clone();
        match case {
            0 => s.current = 1,
            1 => s.profile_mut().scale = f32::NAN,
            2 => s.profile_mut().process = r"C:\demo.exe".into(),
            3 => s.profile_mut().x = 32_769,
            4 => s.design_mut().name = " ".into(),
            5 => s.design_mut().tags = "a\nb".into(),
            6 => s.design_mut().layers = vec![Layer::default(); MAX_LAYERS + 1],
            7 => s.design_mut().layers[0].angle = f32::INFINITY,
            8 => s.design_mut().style.speed = 0.,
            9 => s.design_mut().style.shadow = 17.,
            10 => s.design_mut().style.glow = 17.,
            11 => s.prefs.shortcuts[2].key = 123,
            12 => s.prefs.background = 4,
            _ => s.prefs.zoom = 17.,
        }
        assert!(s.validate().is_err(), "case {case}");
    }
    let mut unknown = serde_json::to_value(&initial).unwrap();
    unknown["prefs"]["command"] = "invalid".into();
    assert!(storage::parse(&serde_json::to_vec(&unknown).unwrap()).is_err());
    let mut wrong_id = initial.profile().clone();
    wrong_id.design = 2;
    assert!(
        Package::from_json(
            &Package::new(initial.design(), Some(&wrong_id))
                .json()
                .unwrap()
        )
        .is_err()
    );
}

#[test]
fn offsets_in_screen_gaps_and_partial_intersections() {
    let display = Display {
        name: "primary".into(),
        primary: true,
        hz: 120,
        dpi: 144,
        area: Bounds {
            left: -1920,
            top: 0,
            width: 1920,
            height: 1080,
        },
    };
    let monitors = [display];
    assert!(intersects(&monitors, (-1500, 780), 40));
    assert!(intersects(&monitors, (14, 1060), 40));
    assert!(!intersects(&monitors, (20, 400), 40));
    assert!(!intersects(&monitors, (-20, 1100), 40));
    assert!(!intersects(&[], (0, 0), 40));
}
#[test]
fn thumbnail_cache_and_layer_deserialization_are_bounded() {
    let mut d = basic(Layer::new(Shape::Ring, MINT, 128., 24.));
    d.style.scale = 4.;
    d.style.glow = 16.;
    d.layers[0].x = -128.;
    d.validate().unwrap();
    let thumb = Renderer::default()
        .draw(&d, render::thumbnail_scale(&d), 0., false)
        .unwrap();
    assert!(thumb.width() <= 256);
    d.layers = vec![Layer::default(); MAX_LAYERS];
    let valid = Package::new(&d, None).json().unwrap();
    assert!(Package::from_json(&valid).is_ok());
    d.layers.push(Layer::default());
    let invalid = Package::new(&d, None).json().unwrap();
    assert!(Package::from_json(&invalid).is_err());
}
