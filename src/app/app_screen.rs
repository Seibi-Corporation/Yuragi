/// The screens of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppScreen {
    #[default]
    Welcome,
    Editor,
    Library,
    /// The table of a widget.
    Workshop,
    /// DEV ONLY.
    Gallery,
}
