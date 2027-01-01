use std::sync::LazyLock;

use usvg::FontdbResolver;
use usvg::fontdb::Database;

use crate::core::theme::YuragiTypography;

/// The fonts for the words of a drawing: the ones of the app, whatever name it
/// asks for, so a drawing is the same in every computer.
pub static FONTS: LazyLock<FontdbResolver> = LazyLock::new(|| {
    FontdbResolver::new(|| {
        let mut fonts = Database::new();
        for file in YuragiTypography::FILES {
            fonts.load_font_data(file.to_vec());
        }
        fonts.set_serif_family(YuragiTypography::FAMILY);
        fonts
    })
});
