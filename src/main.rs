//! Picks the implementations and opens the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::ExitCode;

use yuragi::app::{self, YuragiApp};
use yuragi::core::config::AppEnvironment;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::core::platform::{
    AppPaths, CrashReport, NativeFileChooser, NativeMicrophone, NativeSpeaker, NetDownloader,
};
use yuragi::core::theme::YuragiBrand;
use yuragi::features::editor::{
    DeskState, DocumentState, FileDeskRepository, FileDiagramRepository, FileLogoRepository,
    FileTextureRepository, FileWidgetRepository, LibraryState, LogoDesk, PackShelf, RecordDesk,
    SoundRoom,
};
use yuragi::features::settings::{FileSettingsRepository, SettingsState};
use yuragi::features::updates::{FileUpdateRepository, UpdateDesk};

fn main() -> ExitCode {
    CrashReport::watch(AppPaths::crashes_file(), YuragiBrand::FULL_NAME);
    let settings = FileSettingsRepository::new(AppPaths::settings_file());
    let settings = SettingsState::load(Box::new(settings));
    let language = settings.language();
    match catch_unwind(AssertUnwindSafe(|| open(settings))) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(_)) => tell(language, |texts| texts.error_window),
        Err(_) => tell(language, |texts| texts.error_closed),
    }
}

fn tell(language: AppLanguage, words: fn(&YuragiTexts) -> &str) -> ExitCode {
    CrashReport::tell(YuragiBrand::NAME, words(language.texts()));
    ExitCode::FAILURE
}

fn open(settings: SettingsState) -> eframe::Result {
    let diagrams = FileDiagramRepository::new(AppPaths::draft_file());
    let diagrams =
        diagrams.with_recents(AppPaths::recents_file()).with_versions(AppPaths::versions_folder());
    let document = DocumentState::new(Box::new(diagrams), Box::new(NativeFileChooser::default()));
    let widgets = FileWidgetRepository::new(AppPaths::widgets_file());
    let mut library = LibraryState::load(Box::new(widgets));
    let textures = FileTextureRepository::new(AppPaths::textures_folder());
    library.textures = PackShelf::load(Box::new(textures));
    let logos = FileLogoRepository::new(AppPaths::logos_file());
    library.logos = PackShelf::load(Box::new(logos));
    library.logo_desk = LogoDesk::new(Box::new(NetDownloader::default()));
    // The file that was double-clicked in a folder.
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    app::run(|ctx| {
        let mut app = YuragiApp::new(ctx, settings, document, library, AppEnvironment::current());
        let microphone = Box::new(NativeMicrophone::default());
        let desk = FileDeskRepository::new(AppPaths::desk_file());
        app = app.with_desk(DeskState::load(Box::new(desk)));
        app = app.with_sound(SoundRoom::new(Box::new(NativeSpeaker::default()), microphone));
        app = app.with_recording(RecordDesk::new(Box::new(NativeMicrophone::default())));
        if AppEnvironment::current().has_updates() {
            let net = Box::new(NetDownloader::default());
            let updates = FileUpdateRepository::new(net, AppPaths::updates_folder());
            app.set_updates(UpdateDesk::new(Box::new(updates)));
        }
        if let Some(file) = file {
            app.open_file(ctx, file);
        }
        app
    })
}
