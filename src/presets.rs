use crate::model::{Category::*, Design, Layer, MINT, Rgba, Shape, WHITE};

const SKY: Rgba = [71, 203, 255, 255];
const YELLOW: Rgba = [255, 229, 62, 255];
const PINK: Rgba = [255, 74, 153, 255];
const RED: Rgba = [255, 74, 64, 255];
const LIME: Rgba = [180, 255, 55, 255];
const VIOLET: Rgba = [182, 131, 255, 255];
const GOLD: Rgba = [255, 156, 51, 255];

fn cross(color: Rgba, len: f32, width: f32, gap: f32) -> Layer {
    let mut l = Layer::new(Shape::Cross, color, len, width);
    for a in &mut l.arms {
        a.gap = gap
    }
    l
}
fn tee(color: Rgba, len: f32, width: f32, gap: f32) -> Layer {
    let mut l = cross(color, len, width, gap);
    l.arms[0].enabled = false;
    l
}
fn dot(color: Rgba, r: f32) -> Layer {
    Layer::new(Shape::Dot, color, r, 1.)
}
fn ring(color: Rgba, r: f32, w: f32) -> Layer {
    Layer::new(Shape::Ring, color, r, w)
}
fn square(color: Rgba, r: f32, w: f32) -> Layer {
    Layer::new(Shape::Square, color, r, w)
}
fn diamond(color: Rgba, r: f32, w: f32) -> Layer {
    Layer::new(Shape::Diamond, color, r, w)
}
fn chevron(color: Rgba, r: f32, w: f32) -> Layer {
    Layer::new(Shape::Chevron, color, r, w)
}
fn diagonal(mut layer: Layer) -> Layer {
    layer.angle = 45.;
    layer
}
fn filled(mut layer: Layer) -> Layer {
    layer.fill = true;
    layer
}
fn raised(mut layer: Layer, y: f32) -> Layer {
    layer.y = y;
    layer
}

pub fn collection() -> Vec<Design> {
    let rows = [
        (
            "Vector",
            Classic,
            vec![cross(MINT, 8., 2., 4.), dot(WHITE, 1.4)],
        ),
        ("Halo", Circle, vec![ring(SKY, 9., 1.75), dot(SKY, 1.5)]),
        (
            "Ápice",
            Future,
            vec![
                chevron(YELLOW, 7., 2.5),
                raised(chevron(YELLOW, 7., 1.), 5.),
            ],
        ),
        ("Pulso", Dot, vec![dot(PINK, 3.)]),
        ("Norte", Minimal, vec![tee(WHITE, 5., 1.5, 3.)]),
        (
            "Volt",
            Bold,
            vec![diagonal(cross(LIME, 8., 3., 5.)), dot(WHITE, 2.)],
        ),
        ("Lino", Minimal, vec![cross(WHITE, 4., 1., 2.)]),
        ("Brisa", Minimal, vec![ring(MINT, 4., 1.)]),
        ("Cima", Minimal, vec![chevron(SKY, 5., 1.5)]),
        ("Prisma", Minimal, vec![diamond(PINK, 5., 1.)]),
        ("Luz", Minimal, vec![square(YELLOW, 3., 1.)]),
        (
            "Tridente",
            Classic,
            vec![tee(MINT, 8., 2., 4.), dot(MINT, 1.)],
        ),
        ("Coordenada", Classic, vec![cross(SKY, 10., 2., 0.)]),
        ("Delta", Classic, vec![cross(YELLOW, 7., 2., 3.)]),
        ("Filo", Classic, vec![diagonal(cross(WHITE, 6., 1.5, 3.))]),
        (
            "Faro",
            Classic,
            vec![cross(RED, 6., 3., 5.), dot(RED, 1.75)],
        ),
        (
            "Órbita",
            Future,
            vec![
                ring(VIOLET, 10., 1.),
                diagonal(cross(VIOLET, 5., 2., 9.)),
                dot(WHITE, 1.5),
            ],
        ),
        (
            "Radar",
            Future,
            vec![cross(MINT, 6., 2., 7.), ring(MINT, 6., 1.), dot(MINT, 1.)],
        ),
        (
            "Quásar",
            Future,
            vec![
                diamond(SKY, 10., 2.),
                cross(WHITE, 4., 1., 12.),
                dot(SKY, 1.),
            ],
        ),
        (
            "Circuito",
            Future,
            vec![
                square(PINK, 8., 1.),
                diagonal(cross(PINK, 5., 2., 11.)),
                square(WHITE, 2., 1.),
            ],
        ),
        (
            "Eclipse",
            Future,
            vec![
                ring(WHITE, 12., 1.25),
                raised(chevron(GOLD, 6., 2.), -1.),
                raised(dot(WHITE, 1.), 4.),
            ],
        ),
        ("Rubí", Dot, vec![dot(RED, 2.)]),
        ("Hielo", Dot, vec![dot(SKY, 2.5)]),
        ("Cal", Dot, vec![dot(WHITE, 1.5)]),
        ("Píxel", Dot, vec![filled(square(LIME, 2., 1.))]),
        ("Coral", Dot, vec![filled(diamond(GOLD, 3., 1.))]),
        ("Anillo", Circle, vec![ring(MINT, 7., 2.)]),
        (
            "Satélite",
            Circle,
            vec![ring(PINK, 10., 1.5), ring(WHITE, 4., 1.)],
        ),
        ("Sol", Circle, vec![ring(YELLOW, 8., 2.5), dot(YELLOW, 2.)]),
        (
            "Diana",
            Circle,
            vec![ring(WHITE, 12., 1.), ring(RED, 7., 1.5), dot(WHITE, 2.)],
        ),
        (
            "Zenit",
            Circle,
            vec![ring(VIOLET, 9., 2.), tee(WHITE, 4., 1.5, 10.)],
        ),
        (
            "Bengala",
            Bold,
            vec![cross(PINK, 10., 4., 4.), dot(YELLOW, 2.)],
        ),
        ("Impacto", Bold, vec![ring(LIME, 10., 3.), dot(LIME, 3.)]),
        (
            "Señal",
            Bold,
            vec![tee(YELLOW, 12., 4., 4.), dot(WHITE, 2.)],
        ),
        ("Magma", Bold, vec![diamond(GOLD, 11., 3.), dot(RED, 3.)]),
        (
            "Glaciar",
            Bold,
            vec![cross(SKY, 9., 3., 6.), square(WHITE, 3., 1.5)],
        ),
    ];
    rows.into_iter()
        .enumerate()
        .map(|(i, (name, cat, layers))| {
            let mut d = Design::new(i as u64 + 1, name, cat, layers);
            d.style.outline = match cat {
                Minimal => 0.5,
                Bold => 2.,
                _ => 1.,
            };
            d
        })
        .collect()
}
