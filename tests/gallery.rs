//! Formula rendering tests across both offscreen engines.
//!
//! `OffscreenRenderer::new()` is the GPU pipeline a live surface uses and
//! `OffscreenRenderer::cpu()` is the CPU rasteriser; drawing the same
//! `Drawing` through both exercises the engine-scoped font registration —
//! a registration made on one engine means nothing on the other, and each
//! renderer makes its own.

use waterui_core::layout::{Rect, Size};
use waterui_graphics::canvas::Drawing;
use waterui_graphics::color::WorkingColor;
use waterui_graphics::{OffscreenImage, OffscreenRenderer, OffscreenSize};
use waterui_math::ast::MathStyle;
use waterui_math::view::{DEFAULT_MATH_FAMILY, Typeset};
use waterui_text::FontCollection;

const GALLERY: &[(&str, &str)] = &[
    ("quadratic", r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}"),
    ("summation", r"\sum_{k=0}^{n} k^2 = \frac{n(n+1)(2n+1)}{6}"),
    ("definite_integral", r"\int_0^\pi \sin(x)\,\mathrm{d}x = 2"),
    ("euler_identity", r"e^{i\pi} + 1 = 0"),
    ("pythagoras", r"a^2 + b^2 = c^2"),
    ("nested_radical", r"\sqrt{1 + \sqrt{1 + \sqrt{1 + x}}}"),
    ("binomial", r"\binom{n}{k} = \frac{n!}{k!(n-k)!}"),
    ("limit", r"\lim_{h \to 0} \frac{f(x+h) - f(x)}{h}"),
    (
        "continued_fraction",
        r"x = a_0 + \frac{1}{a_1 + \frac{1}{a_2}}",
    ),
    (
        "greek",
        r"\alpha \beta \gamma \delta \epsilon \zeta \eta \theta",
    ),
    ("exponents", r"x^{2n} + y^{2n} = z^{2n}"),
    (
        "stretchy_delimiters",
        r"\left( \frac{a}{b} \right) + \left[ c \right]",
    ),
    ("sub_sup", r"x_i^2 + y_j^2"),
    ("product", r"\prod_{i=1}^{n} i = n!"),
];

/// A formula on white, in a box of `size`: a transparent ground would let a
/// hole in a glyph go unnoticed.
fn on_white(typeset: &Typeset, size: Size) -> Drawing {
    Drawing::record(size, |cx| {
        cx.fill(Rect::from_size(size), WorkingColor::WHITE);
        typeset.record(cx, WorkingColor::BLACK);
    })
}

fn assert_rendered_formula(name: &str, backend: &str, image: &OffscreenImage, size: OffscreenSize) {
    assert_eq!(image.width(), size.width(), "{name} ({backend}) width");
    assert_eq!(image.height(), size.height(), "{name} ({backend}) height");
    let has_ink = image
        .rgba8()
        .as_chunks::<4>()
        .0
        .iter()
        .any(|px| px[0] < 240 || px[1] < 240 || px[2] < 240);
    assert!(
        has_ink,
        "{name} ({backend}) rendered without visible ink on white ground"
    );
}

#[test]
fn renders_the_formula_gallery_on_both_engines() {
    let gpu =
        OffscreenRenderer::new().expect("the formula gallery requires a GPU engine on this host");
    let cpu = OffscreenRenderer::cpu().expect("the formula gallery requires the CPU rasteriser");
    let pixels = OffscreenSize::try_from_pixels(560, 200).expect("the gallery size is nonzero");
    let size = Size::new(560.0, 200.0);

    let fonts = FontCollection::system();
    for &(name, source) in GALLERY {
        let typeset = Typeset::new(
            &fonts,
            DEFAULT_MATH_FAMILY,
            source,
            48.0,
            MathStyle::Display,
        )
        .unwrap_or_else(|error| panic!("could not typeset {source}: {error}"));
        // One drawing renders on both engines, each registering the math face
        // for itself.
        let drawing = on_white(&typeset, size);

        let gpu_image = gpu
            .render_drawing(&drawing, pixels)
            .unwrap_or_else(|error| panic!("could not render {source} on the GPU engine: {error}"));
        assert_rendered_formula(name, "gpu", &gpu_image, pixels);

        let cpu_image = cpu
            .render_drawing(&drawing, pixels)
            .unwrap_or_else(|error| {
                panic!("could not render {source} on the CPU rasteriser: {error}")
            });
        assert_rendered_formula(name, "cpu", &cpu_image, pixels);
    }
}
