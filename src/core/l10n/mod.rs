//! Every text of the app. Edit `arb/`, then run `cargo run -p merge_arb`.

mod app_language;
mod yuragi_search;
#[rustfmt::skip]
mod yuragi_texts;

pub use app_language::AppLanguage;
pub use yuragi_search::YuragiSearch;
pub use yuragi_texts::YuragiTexts;
