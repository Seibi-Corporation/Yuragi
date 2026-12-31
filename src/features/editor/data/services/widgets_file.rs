use serde::{Deserialize, Serialize};

use super::super::models::Widget;
use super::DiagramFile;
use crate::core::errors::Failure;

/// The widgets of a person as they are written in a file.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct WidgetsFile {
    widgets: Vec<WidgetEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct WidgetEntry {
    name: String,
    content: DiagramFile,
}

impl WidgetsFile {
    #[must_use]
    pub fn from_widgets(widgets: &[Widget]) -> Self {
        let widgets = widgets.iter().map(|widget| WidgetEntry {
            name: widget.name.clone(),
            content: DiagramFile::from_diagram(&widget.content),
        });
        Self { widgets: widgets.collect() }
    }

    pub fn into_widgets(self) -> Result<Vec<Widget>, Failure> {
        let widgets = self.widgets.into_iter().map(|entry| {
            let content = entry.content.into_draft()?.diagram;
            Ok(Widget { name: entry.name, content })
        });
        widgets.collect()
    }
}
