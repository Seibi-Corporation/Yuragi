use egui::{ColorImage, Id, Image, Response, TextureHandle, TextureOptions, Ui, vec2};

use crate::core::theme::{YuragiBrand, YuragiLogoFile, YuragiTheme};

/// The logo in the version of the current theme, never stretched.
#[must_use]
pub struct YuragiLogo {
    width: f32,
    file: fn(YuragiTheme) -> YuragiLogoFile,
}

impl YuragiLogo {
    pub const fn horizontal(width: f32) -> Self {
        Self { width, file: YuragiBrand::horizontal }
    }

    pub const fn symbol(width: f32) -> Self {
        Self { width, file: YuragiBrand::symbol }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let texture = texture(ui, (self.file)(YuragiTheme::current(ui.ctx())));
        let size = vec2(self.width, self.width / texture.aspect_ratio());
        ui.add(Image::from_texture((texture.id(), size)).alt_text(YuragiBrand::NAME))
    }
}

/// The picture on the graphics card: decoded once and kept.
fn texture(ui: &Ui, file: YuragiLogoFile) -> TextureHandle {
    let id = Id::unique(("yuragi_logo", file.name));
    if let Some(texture) = ui.data(|data| data.get_temp(id)) {
        return texture;
    }
    let options = TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let texture = ui.ctx().load_texture(file.name, decode(file.png), options);
    ui.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

/// The files travel inside the app and a test decodes them all, so the empty
/// picture is only a way to never crash.
fn decode(png: &[u8]) -> ColorImage {
    image::load_from_memory(png).map_or_else(
        |_| ColorImage::example(),
        |picture| {
            let picture = picture.to_rgba8();
            let size = [picture.width() as usize, picture.height() as usize];
            ColorImage::from_rgba_unmultiplied(size, &picture)
        },
    )
}
