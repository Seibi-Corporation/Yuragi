use egui::Color32;

/// A color written as people do, as `#d94a2b`.
pub struct YuragiColorCode;

impl YuragiColorCode {
    /// With two more digits only when something is seen through it.
    #[must_use]
    pub fn write([red, green, blue, solid]: [u8; 4]) -> String {
        let code = format!("#{red:02x}{green:02x}{blue:02x}");
        if solid == u8::MAX { code } else { format!("{code}{solid:02x}") }
    }

    /// The sign is not needed, nor all of the digits.
    #[must_use]
    pub fn read(text: &str) -> Option<[u8; 4]> {
        let code = ["#", text.trim().trim_start_matches('#')].concat();
        Color32::from_hex(&code).ok().map(|color| color.to_srgba_unmultiplied())
    }
}
