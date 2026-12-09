//! Math Example - Demonstrates mathematical formula rendering in `WaterUI`.

use waterui::app::{App, Windows};
use waterui::prelude::*;
use waterui::preview;
use waterui_math::view::Math;

const FORMULA_FONT_SIZE: f32 = 48.0;

fn formula(source: &'static str) -> impl View {
    Math::new(source)
        .display()
        .font_size(FORMULA_FONT_SIZE)
        .padding()
}

/// Quadratic formula.
#[preview(width = 560, height = 200)]
pub fn quadratic() -> impl View {
    formula(r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}")
}

/// Sum of squares.
#[preview(width = 560, height = 200)]
pub fn summation() -> impl View {
    formula(r"\sum_{k=0}^{n} k^2 = \frac{n(n+1)(2n+1)}{6}")
}

/// Definite integral.
#[preview(width = 560, height = 200)]
pub fn definite_integral() -> impl View {
    formula(r"\int_0^\pi \sin(x)\,\mathrm{d}x = 2")
}

/// Euler's identity.
#[preview(width = 560, height = 200)]
pub fn euler_identity() -> impl View {
    formula(r"e^{i\pi} + 1 = 0")
}

/// Pythagorean theorem.
#[preview(width = 560, height = 200)]
pub fn pythagoras() -> impl View {
    formula(r"a^2 + b^2 = c^2")
}

/// Nested radical.
#[preview(width = 560, height = 200)]
pub fn nested_radical() -> impl View {
    formula(r"\sqrt{1 + \sqrt{1 + \sqrt{1 + x}}}")
}

/// Binomial coefficient.
#[preview(width = 560, height = 200)]
pub fn binomial() -> impl View {
    formula(r"\binom{n}{k} = \frac{n!}{k!(n-k)!}")
}

/// Limit definition of the derivative.
#[preview(width = 560, height = 200)]
pub fn limit() -> impl View {
    formula(r"\lim_{h \to 0} \frac{f(x+h) - f(x)}{h}")
}

/// Continued fraction.
#[preview(width = 560, height = 200)]
pub fn continued_fraction() -> impl View {
    formula(r"x = a_0 + \frac{1}{a_1 + \frac{1}{a_2}}")
}

/// Greek letters.
#[preview(width = 560, height = 200)]
pub fn greek() -> impl View {
    formula(r"\alpha \beta \gamma \delta \epsilon \zeta \eta \theta")
}

/// Exponents.
#[preview(width = 560, height = 200)]
pub fn exponents() -> impl View {
    formula(r"x^{2n} + y^{2n} = z^{2n}")
}

/// Stretchy delimiters.
#[preview(width = 560, height = 200)]
pub fn stretchy_delimiters() -> impl View {
    formula(r"\left( \frac{a}{b} \right) + \left[ c \right]")
}

/// Subscripts and superscripts.
#[preview(width = 560, height = 200)]
pub fn sub_sup() -> impl View {
    formula(r"x_i^2 + y_j^2")
}

/// Product notation.
#[preview(width = 560, height = 200)]
pub fn product() -> impl View {
    formula(r"\prod_{i=1}^{n} i = n!")
}

/// Scrollable gallery of all formula examples.
#[preview]
pub fn demo() -> impl View {
    scroll(
        vstack((
            text("WaterUI Math Gallery").title(),
            Divider,
            vstack((
                quadratic(),
                summation(),
                definite_integral(),
                euler_identity(),
                pythagoras(),
                nested_radical(),
                binomial(),
            ))
            .spacing(12.0),
            vstack((
                limit(),
                continued_fraction(),
                greek(),
                exponents(),
                stretchy_delimiters(),
                sub_sup(),
                product(),
            ))
            .spacing(12.0),
        ))
        .spacing(12.0)
        .padding(),
    )
}

/// Builds the math example app.
pub fn app(env: Environment) -> App<impl Windows> {
    App::new(env).window(Window::new("", demo))
}
