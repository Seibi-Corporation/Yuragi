use super::super::models::Desk;

/// Keeps where the panels are between one use and the next. A desk that cannot
/// be kept is not a problem to tell: the next time it is as it came.
pub trait DeskRepository {
    fn load(&self) -> Desk;
    fn save(&self, desk: &Desk);
}
