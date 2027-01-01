//! The parts of a formula that are written with a button.

/// What is written, and the text of its drawing.
pub const MATH_SIGNS: [[&str; 2]; 14] = [
    [r"\frac{a}{b}", r"\frac{a}{b}"],
    [r"^{2}", r"x^{2}"],
    [r"_{1}", r"x_{1}"],
    [r"\sqrt{x}", r"\sqrt{x}"],
    [r"\sum_{i=1}^{n} ", r"\sum"],
    [r"\int_{a}^{b} ", r"\int"],
    [r"\lim_{x \to 0} ", r"\lim"],
    [r"\frac{\partial f}{\partial x}", r"\frac{\partial f}{\partial x}"],
    [
        r"\begin{bmatrix} a & b \\ c & d \end{bmatrix}",
        r"\begin{bmatrix} a & b \\ c & d \end{bmatrix}",
    ],
    [r"\vec{v}", r"\vec{v}"],
    [r"\theta ", r"\theta"],
    [r"\infty ", r"\infty"],
    [r"\textcolor{red}{x}", r"\textcolor{#d23c2a}{x}"],
    [r"\text{a}", r"\text{ab}"],
];

/// Whole formulas, to begin with one.
pub const MATH_EXAMPLES: [&str; 6] = [
    r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
    r"e^{i\pi} + 1 = 0",
    r"\int_{-\infty}^{\infty} e^{-x^2} \, dx = \sqrt{\pi}",
    r"\frac{\partial T}{\partial t} = \alpha \nabla^2 T",
    r"R = \begin{bmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{bmatrix}",
    r"\rho \left( \frac{\partial \mathbf{u}}{\partial t} + \mathbf{u} \cdot \nabla \mathbf{u} \right) = -\nabla p + \mu \nabla^2 \mathbf{u} + \rho \mathbf{g}",
];
