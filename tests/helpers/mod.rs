//! Shared by the tests.

pub mod app_harness;
pub mod bench;
pub mod circuit_scenes;
mod compiler_scenes;
pub mod contrast;
pub mod cube_scenes;
mod desk_scenes;
pub mod fake_files;
pub mod fake_settings;
pub mod fake_sound;
pub mod fake_widgets;
pub mod film;
pub mod focus_ring_audit;
pub mod logic_scenes;
mod page_scenes;
pub mod sample_circuit;
pub mod sample_cubes;
pub mod sample_diagram;
pub mod sample_drawing;
pub mod sample_film;
pub mod sample_lesson;
pub mod sample_lever;
pub mod sample_library;
pub mod sample_logic;
pub mod sample_logos;
pub mod sample_picture;
pub mod sample_recording;
pub mod sample_sound;
pub mod sample_texts;
pub mod sample_uml;
pub mod sample_video;
pub mod source_files;
pub mod story_scenes;
mod svg_scenes;
pub mod tech_scenes;

pub use app_harness::{AppHarness, Scene, open_menu};
