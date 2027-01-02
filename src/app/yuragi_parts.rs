use super::YuragiApp;
use crate::features::editor::{DeskState, RecordDesk, SoundRoom};
use crate::features::updates::UpdateDesk;

/// What the computer gives to the app: where things are kept, and who is heard.
impl YuragiApp {
    #[must_use]
    pub fn with_desk(mut self, desk: DeskState) -> Self {
        *self.editor.desk_mut() = desk;
        self
    }

    #[must_use]
    pub const fn desk(&self) -> &DeskState {
        self.editor.desk()
    }

    pub const fn desk_mut(&mut self) -> &mut DeskState {
        self.editor.desk_mut()
    }

    /// Gives it the speakers and the microphone. Without them it is silent.
    #[must_use]
    pub fn with_sound(mut self, room: SoundRoom) -> Self {
        self.editor.state_mut().room = room;
        self
    }

    /// Who hears the person while the window is recorded.
    #[must_use]
    pub fn with_recording(mut self, recording: RecordDesk) -> Self {
        *self.editor.recording_mut() = recording;
        self
    }

    pub const fn recording_mut(&mut self) -> &mut RecordDesk {
        self.editor.recording_mut()
    }

    #[must_use]
    pub const fn recording(&self) -> &RecordDesk {
        self.editor.recording()
    }

    /// Who says if there is a new version. Without it, the app never looks.
    pub fn set_updates(&mut self, updates: UpdateDesk) {
        self.updates = updates;
    }

    #[must_use]
    pub const fn updates(&self) -> &UpdateDesk {
        &self.updates
    }
}
