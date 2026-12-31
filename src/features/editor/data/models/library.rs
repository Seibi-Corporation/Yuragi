use super::{Gestures, OwnAnimation, Widget};
use crate::core::motion::YuragiCurve;

/// What a person keeps to use in every diagram.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Library {
    pub widgets: Vec<Widget>,
    pub curves: Vec<SavedCurve>,
    pub animations: Vec<OwnAnimation>,
    pub gestures: Gestures,
}

/// A curve with the name a person gave it.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedCurve {
    pub name: String,
    pub curve: YuragiCurve,
}
