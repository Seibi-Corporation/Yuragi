use egui::Context;

use super::super::super::super::data::models::{
    Chip, ChipKind, CircuitGroup, Cube, CubeKind, Diagram, Label, ShapeKind, StoryKind, TaleKind,
    Tech,
};
use super::super::super::super::data::services::TECHS;
use super::super::super::state::{Adding, EditorState, Finding, LibraryState, NewObject};
use super::super::fields::state_fields::template;
use super::super::names::action_looks::can_do;
use super::super::names::chip_names::chip_name;
use super::super::names::circuit_names::circuit_name;
use super::super::names::cube_names::cube_name;
use super::super::names::editor_names::{kind_name, short_name};
use super::super::names::help::about;
use super::super::names::story_names::story_name;
use super::super::names::tale_names::label_words;
use super::super::panels::circuits_panel::drawn;
use super::super::panels::pages_menu::page_name;
use super::super::panels::shapes_panel::uml_figures;
use crate::core::l10n::{YuragiSearch, YuragiTexts};
use crate::core::shortcuts::YuragiAction;

/// One answer, with its name.
#[derive(Debug, Clone)]
pub struct Found {
    pub name: String,
    pub what: Finding,
    /// It would do something now.
    pub is_ready: bool,
}

/// The ones of each group, that go apart.
pub struct FoundGroup {
    pub title: &'static str,
    pub all: Vec<Found>,
}

/// How many of each group are seen. With one more letter there are fewer.
const MOST: usize = 12;

/// The best answers for some words. Without words, what was used last and what
/// is used the most.
pub fn find(
    texts: &YuragiTexts,
    state: &EditorState,
    library: &LibraryState,
    words: &str,
) -> Vec<FoundGroup> {
    let words = words.trim();
    if words.is_empty() {
        let last = state.last_found().iter();
        let last = last.filter_map(|what| {
            Some(Found {
                name: name(*what, texts, library)?,
                what: *what,
                is_ready: is_ready(*what, state),
            })
        });
        let usual = [
            YuragiAction::FromText,
            YuragiAction::Test,
            YuragiAction::Present,
            YuragiAction::Export,
            YuragiAction::Library,
            YuragiAction::Learn,
        ];
        let usual = usual.map(|action| act(action, texts, state)).to_vec();
        let groups = [(texts.finder_last, last.collect()), (texts.finder_do, usual)];
        return groups.into_iter().map(|(title, all)| FoundGroup { title, all }).collect();
    }
    let actions = YuragiAction::ALL
        .into_iter()
        .filter(|action| !matches!(action, YuragiAction::Find | YuragiAction::Menu));
    let actions = actions.map(|action| act(action, texts, state)).collect();
    let groups = [
        (texts.finder_add, things(texts, library)),
        (texts.finder_do, actions),
        (texts.finder_go, places(texts, state)),
    ];
    let mut groups: Vec<_> = groups
        .into_iter()
        .filter_map(|(title, all)| {
            let mut ranked: Vec<_> = all
                .into_iter()
                .filter_map(|one| {
                    // What does nothing now goes after the rest.
                    Some(((!one.is_ready, worth(&one, texts, words)?), one))
                })
                .collect();
            ranked.sort_by_key(|(rank, _)| *rank);
            let best = ranked.first()?.0;
            let all = ranked.into_iter().take(MOST).map(|(_, one)| one).collect();
            Some((best, FoundGroup { title, all }))
        })
        .collect();
    // The group with the best answer goes first.
    groups.sort_by_key(|(best, _)| *best);
    groups.into_iter().map(|(_, group)| group).collect()
}

/// How good an answer is, the least first. An action is also found by what it
/// does, after the ones that have that name.
fn worth(one: &Found, texts: &YuragiTexts, words: &str) -> Option<(bool, usize)> {
    if let Some(rank) = YuragiSearch::rank(&one.name, words) {
        return Some((false, rank));
    }
    let Finding::Act(action) = one.what else { return None };
    Some((true, YuragiSearch::rank(about(action, texts)?, words)?))
}

fn is_ready(what: Finding, state: &EditorState) -> bool {
    !matches!(what, Finding::Act(action) if !can_do(action, state))
}

fn act(action: YuragiAction, texts: &YuragiTexts, state: &EditorState) -> Found {
    let what = Finding::Act(action);
    Found { name: action.label(texts).to_owned(), what, is_ready: is_ready(what, state) }
}

fn add(name: &str, adding: Adding) -> Found {
    Found { name: name.to_owned(), what: Finding::Add(adding), is_ready: true }
}

/// Everything that can be added, in the order of the panel.
fn things(texts: &YuragiTexts, library: &LibraryState) -> Vec<Found> {
    let widgets = library.widgets().iter().enumerate();
    let mut all: Vec<_> =
        widgets.map(|(index, widget)| add(&widget.name, Adding::Widget(index))).collect();
    let figures = ShapeKind::FIGURES.into_iter().chain(ShapeKind::PARTS);
    all.extend(figures.map(|kind| add(kind_name(kind, texts), Adding::Shape(kind))));
    let uml = uml_figures(texts).into_iter();
    all.extend(uml.map(|(kind, name, words)| add(name, Adding::Filled(kind, words))));
    all.extend(ChipKind::all().map(|kind| add(chip_name(kind, texts), Adding::Chip(kind))));
    let circuits = CircuitGroup::ALL.into_iter().flat_map(CircuitGroup::kinds).copied();
    all.extend(circuits.map(|kind| add(circuit_name(kind, texts), Adding::Circuit(kind))));
    all.extend(stories().map(|kind| add(story_name(kind, texts), Adding::Story(kind))));
    all.extend(Label::THINGS.map(|one| add(label_words(one, texts), Adding::Thing(one))));
    all.extend(TECHS.iter().map(|(name, kind, _)| add(name, Adding::Tech(name, *kind))));
    let cubes = [&CubeKind::SOURCES[..], &CubeKind::LINES, &CubeKind::MACHINES, &CubeKind::PLAIN];
    let cubes = cubes.into_iter().flatten().copied();
    all.extend(cubes.map(|kind| add(cube_name(kind, texts), Adding::Cube(kind))));
    all
}

fn stories() -> impl Iterator<Item = StoryKind> {
    let counted = [
        &StoryKind::SORTING[..],
        &StoryKind::FINDING,
        &StoryKind::KEEPING,
        &StoryKind::WALKING,
        &StoryKind::SOLVING,
        &StoryKind::ROWS,
        &StoryKind::WORKING,
    ];
    let tales = [&TaleKind::WEB[..], &TaleKind::SERVERS, &TaleKind::DATA, &TaleKind::FRAMEWORKS];
    let tales = tales.into_iter().flatten().copied().map(StoryKind::Tale);
    counted.into_iter().flatten().copied().chain(tales)
}

/// The pages, and what is drawn in this one and has words.
fn places(texts: &YuragiTexts, state: &EditorState) -> Vec<Found> {
    let pages = state.diagram().pages();
    let here = state.diagram().page();
    let others = pages.iter().enumerate().filter(|(index, _)| *index != here);
    let pages = others.map(|(index, page)| Found {
        name: page_name(&page.name, index, texts),
        what: Finding::Page(index),
        is_ready: true,
    });
    let drawn = state.diagram().shapes().iter().filter(|shape| !shape.text.trim().is_empty());
    let drawn = drawn.map(|shape| Found {
        name: short_name(shape, texts),
        what: Finding::See(shape.id),
        is_ready: true,
    });
    pages.chain(drawn).collect()
}

/// The name of something that was used before. Nothing when it is gone.
fn name(what: Finding, texts: &YuragiTexts, library: &LibraryState) -> Option<String> {
    if let Finding::Act(action) = what {
        return Some(action.label(texts).to_owned());
    }
    things(texts, library).into_iter().find(|one| one.what == what).map(|one| one.name)
}

/// Where it is in the panel: several things have the same name.
pub fn where_it_is(adding: Adding, texts: &YuragiTexts) -> &'static str {
    match adding {
        Adding::Shape(_) => texts.chips_panel_shapes,
        Adding::Filled(..) => texts.uml_panel,
        Adding::Chip(kind) => {
            let has = |groups: &[&[ChipKind]]| groups.iter().any(|group| group.contains(&kind));
            if has(&[&ChipKind::GATES, &ChipKind::SOURCES, &ChipKind::LINES]) {
                texts.chips_panel_logic
            } else if has(&[&ChipKind::CHOOSERS, &ChipKind::ARITHMETIC]) {
                texts.chips_panel_sums
            } else if has(&[&ChipKind::FLIPS, &ChipKind::MEMORY]) {
                texts.chips_panel_memory
            } else {
                texts.chips_panel_devices
            }
        }
        Adding::Circuit(_) => texts.circuits_panel,
        Adding::Story(_) => texts.stories_panel,
        Adding::Tech(..) | Adding::Thing(_) => texts.techs_panel,
        Adding::Cube(_) => texts.cubes_panel,
        Adding::Widget(_) => texts.editor_my_widgets,
    }
}

/// Makes what was chosen.
pub fn made(
    ctx: &Context,
    adding: Adding,
    texts: &YuragiTexts,
    library: &LibraryState,
) -> Option<NewObject> {
    Some(match adding {
        Adding::Shape(kind) => NewObject::Shape(kind),
        Adding::Filled(kind, words) => NewObject::Filled(kind, words),
        Adding::Chip(kind) => NewObject::Chip(Chip::new(kind)),
        Adding::Circuit(kind) => NewObject::Pieces(Diagram::clone(&*drawn(ctx, kind)?)),
        Adding::Story(kind @ StoryKind::Tale(_)) => NewObject::Widget(template(kind, texts)),
        Adding::Story(kind) => NewObject::Story(kind),
        Adding::Tech(name, kind) => NewObject::Tech(Tech::new(name, kind)),
        Adding::Thing(label) => NewObject::Tech(Tech::thing(label_words(label, texts), label)),
        Adding::Cube(kind) => NewObject::Cube(Cube::new(kind)),
        Adding::Widget(index) => NewObject::Widget(library.widgets().get(index)?.content.clone()),
    })
}
