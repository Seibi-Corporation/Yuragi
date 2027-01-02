//! The `Yuragi*` pieces: screens use these, never the ones of egui directly.

mod brand;
mod buttons;
mod dialogs;
mod feedback;
mod fields;
mod interaction;
mod layout;
mod menus;
mod selection;
mod text;

pub use brand::{YuragiFlagView, YuragiIconView, YuragiLivingDrops, YuragiLogo};
pub use buttons::{YuragiButton, YuragiButtonVariant, YuragiIconButton};
pub use dialogs::{YuragiDialog, YuragiDialogAnswer, YuragiModal};
pub use feedback::{YuragiNotice, YuragiProgress, YuragiToast, YuragiToastEnd, YuragiTone};
pub use fields::{
    YuragiCodeField, YuragiColorField, YuragiColorWords, YuragiNumberField, YuragiSlider,
    YuragiTextField,
};
pub use interaction::{YuragiAbout, YuragiFade, YuragiFocusRing, YuragiSpot, YuragiTooltip};
pub use layout::{
    YuragiFold, YuragiPage, YuragiScroll, YuragiScrollEdge, YuragiSection, YuragiView,
};
pub use menus::{YuragiMenu, YuragiMenuRow};
pub use selection::{
    YuragiCheck, YuragiChoice, YuragiChoiceGroup, YuragiIconSelect, YuragiSelect,
    YuragiSwatchChoice, YuragiSwatchPicker,
};
pub use text::YuragiText;
