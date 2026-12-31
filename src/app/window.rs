use std::sync::Arc;

use eframe::{NativeOptions, egui::ViewportBuilder, icon_data};

use super::YuragiApp;
use crate::core::theme::{YuragiBrand, YuragiSizes};

/// Opens the window and keeps it until the person closes it.
pub fn run(create: impl FnOnce(&egui::Context) -> YuragiApp) -> eframe::Result {
    let mut viewport = ViewportBuilder::default()
        .with_app_id(YuragiBrand::APP_ID)
        .with_title(YuragiBrand::NAME)
        .with_inner_size(YuragiSizes::WINDOW)
        .with_min_inner_size(YuragiSizes::WINDOW_MIN);
    if let Ok(icon) = icon_data::from_png_bytes(YuragiBrand::WINDOW_ICON) {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = NativeOptions { viewport, centered: true, ..Default::default() };
    let app = |cc: &eframe::CreationContext<'_>| -> Result<Box<dyn eframe::App>, _> {
        Ok(Box::new(create(&cc.egui_ctx)))
    };
    eframe::run_native(YuragiBrand::NAME, options, Box::new(app))
}
