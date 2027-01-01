use egui::{Align, Layout, Ui};

use super::super::super::super::data::services::{Player, TruthTable};
use super::super::super::state::EditorState;
use super::super::names::help::tip;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiMotion, YuragiSizes, YuragiSpacing};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiIconButton, YuragiSelect, YuragiText,
    YuragiTooltip,
};

/// What shows over the canvas while the diagram is used.
pub struct PlayBar;

impl PlayBar {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        ui.horizontal(|ui| {
            let stop = YuragiButton::new(texts.editor_stop, YuragiButtonVariant::Accent);
            let tip = tip(ui, texts, texts.editor_stop, YuragiAction::Test);
            let stop = YuragiTooltip::show(stop.icon(YuragiIcons::STOP).show(ui), &tip);
            ui.add_space(YuragiSpacing::GAP_4);
            let muted = YuragiColors::of(ui.ctx()).muted;
            let taken = Self::tools_width(state);
            let room = (ui.available_width() - taken).max(0.0);
            ui.scope(|ui| {
                ui.set_max_width(room);
                YuragiText::body(texts.editor_testing).color(muted).truncated().show(ui);
            });
            let layout = Layout::right_to_left(Align::Center);
            ui.with_layout(layout, |ui| tools(ui, texts, state));
            // The window over everything answers to Escape first.
            let by_keys = state.table.is_none()
                && (YuragiKeys::pressed(ui, YuragiAction::Test)
                    || ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::CANCEL)));
            if stop.clicked() || by_keys {
                state.stop_test();
            }
        });
    }

    /// The room that what goes on the right takes.
    fn tools_width(state: &EditorState) -> f32 {
        let Some(circuit) = state.player().and_then(Player::circuit) else { return 0.0 };
        let button = YuragiSizes::CONTROL + YuragiSpacing::GAP_8;
        let clock = if circuit.has_time() { 2.0 * button + YuragiSizes::PACE } else { 0.0 };
        2.0 * button + clock + YuragiSpacing::GAP_16
    }
}

/// What a circuit has: its time, how it went, and its table. From right to left.
fn tools(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let shows_times = state.shows_times;
    let Some(player) = state.player_mut() else { return };
    let Some(circuit) = player.circuit() else { return };
    let has_time = circuit.has_time();
    let has_table = TruthTable::ends(player.diagram(), circuit).iter().all(|ends| !ends.is_empty());
    let (mut opens_table, mut turns_times) = (false, false);
    if has_table {
        opens_table =
            YuragiIconButton::new(YuragiIcons::TABLE, texts.chips_table).show(ui).clicked();
    }
    if !player.traces().all.is_empty() {
        let times = YuragiIconButton::new(YuragiIcons::TIMES, texts.chips_times);
        turns_times = times.selected(shows_times).show(ui).clicked();
    }
    if has_time {
        let names = YuragiMotion::PACES.map(|pace| [pace.to_string(), '×'.to_string()].concat());
        let paces: Vec<_> = YuragiMotion::PACES
            .into_iter()
            .zip(&names)
            .map(|(value, label)| YuragiChoice { value, label })
            .collect();
        if let Some(pace) =
            YuragiSelect::new(texts.chips_pace, &paces).inline().show(ui, player.pace())
        {
            player.set_pace(pace);
        }
        if YuragiIconButton::new(YuragiIcons::STEP, texts.chips_step).show(ui).clicked() {
            player.step();
        }
        let is_paused = player.is_paused();
        let (icon, words) = if is_paused {
            (YuragiIcons::PLAY, texts.chips_resume)
        } else {
            (YuragiIcons::PAUSE, texts.chips_pause)
        };
        if YuragiIconButton::new(icon, words).show(ui).clicked() {
            player.pause(!is_paused);
        }
    }
    if opens_table {
        state.table = TruthTable::of(state.diagram());
    }
    if turns_times {
        state.turn_times();
    }
}
