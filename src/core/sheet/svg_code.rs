use std::fmt::Write as _;

/// Adds an attribute to the tag that is open.
pub fn attribute(code: &mut String, name: &str, value: &str) {
    let _ = write!(code, r#" {name}="{value}""#);
}

/// A color, and how solid it is when it is not all.
pub fn color(code: &mut String, name: &str, opacity: &str, [red, green, blue, solid]: [u8; 4]) {
    attribute(code, name, &format!("#{red:02x}{green:02x}{blue:02x}"));
    if solid < u8::MAX {
        // Three decimals are enough to tell each of them.
        attribute(code, opacity, &format!("{:.3}", f32::from(solid) / f32::from(u8::MAX)));
    }
}

/// With two decimals at most, and none when they say nothing.
#[must_use]
pub fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

#[must_use]
pub fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
