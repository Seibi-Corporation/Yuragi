use egui::{Id, Rect, Ui};

/// Finds a control by its name, to point at it. A lesson says which one it
/// looks for, and the control says where it is when it is drawn.
pub struct YuragiSpot;

#[derive(Debug, Clone, Default)]
struct Search {
    label: String,
    /// It has just been asked for: it comes into view.
    is_new: bool,
    found: Option<(Rect, u64)>,
}

impl YuragiSpot {
    /// Looks for a control from now on, or for none.
    pub fn look_for(ctx: &egui::Context, label: Option<&str>) {
        ctx.data_mut(|data| {
            let search = data.get_temp_mut_or_default::<Search>(id());
            let label = label.unwrap_or_default();
            if search.label != label {
                *search = Search { label: label.to_owned(), is_new: true, found: None };
            }
        });
    }

    /// Where it is, if it is in view.
    #[must_use]
    pub fn found(ctx: &egui::Context) -> Option<Rect> {
        let now = ctx.cumulative_pass_nr();
        let found = ctx.data(|data| data.get_temp::<Search>(id())).and_then(|one| one.found);
        found.filter(|(_, pass)| pass + 1 >= now).map(|(rect, _)| rect)
    }

    /// Every control says where it is.
    pub fn tell(ui: &Ui, label: &str, rect: Rect) {
        let pass = ui.ctx().cumulative_pass_nr();
        let (is_seen, clip) = (ui.is_rect_visible(rect), ui.clip_rect());
        let comes = ui.data_mut(|data| {
            // Almost always nobody looks for anything.
            let mut search = data.get_temp::<Search>(id()).filter(|one| !one.label.is_empty())?;
            // The first one with that name, or a list would jump between two.
            if search.label != label || search.found.is_some_and(|(_, last)| last == pass) {
                return None;
            }
            let comes = std::mem::take(&mut search.is_new);
            search.found = is_seen.then_some((rect.intersect(clip), pass));
            data.insert_temp(id(), search);
            Some(comes)
        });
        if comes == Some(true) {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
            ui.ctx().request_repaint();
        }
    }
}

fn id() -> Id {
    Id::unique("yuragi_spot")
}
