//! Walks every control with the Tab key and reads the pixels of its ring.

use std::collections::BTreeSet;

use egui::accesskit::Role;
use egui::emath::GuiRounding as _;
use egui::{Color32, Key, Pos2, Rect, pos2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use image::RgbaImage;
use yuragi::core::theme::{YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes};
use yuragi::features::editor::{Chip, ConnectorRoute, DeskPlace, Diagram, Lanes, ObjectId};

use super::AppHarness;
use super::contrast::contrast;

const GRAPHIC: f32 = 3.0;
const CONTROLS: [Role; 3] = [Role::Button, Role::RadioButton, Role::SpinButton];
/// More than any screen has: the walk must end by itself.
const MOST_CONTROLS: usize = 200;

/// Visits every control once and returns their names, in order. Panics when a
/// ring is missing, cut, covered, hard to see or over another control.
pub fn audit(harness: &mut AppHarness, title: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    for _ in 0..MOST_CONTROLS {
        harness.key_press(Key::Tab);
        // Before the name of the control comes, which takes its time.
        harness.run_steps(5);
        // A long scroll takes a little more.
        for _ in 0..5 {
            let before = focused(harness);
            harness.step();
            if focused(harness) == before {
                break;
            }
        }
        let Some((name, rect)) = focused(harness) else { continue };
        if !seen.insert(name.clone()) {
            return names;
        }
        check(harness, &format!("{title}, {name}"), rect);
        names.push(name);
    }
    panic!("{title}: the Tab key never came back to the start");
}

pub fn focused(harness: &AppHarness) -> Option<(String, Rect)> {
    harness.query_all_by(|node| node.is_focused()).find_map(|node| {
        if node.accesskit_node().role() == Role::Window {
            return None;
        }
        let label = node.accesskit_node().label();
        let label = label.unwrap_or_else(|| panic!("{node:?} has no name"));
        Some((label, node.rect()))
    })
}

/// How many pixels of the ring color there are around a control.
pub fn ring_pixels(harness: &mut AppHarness, rect: Rect) -> usize {
    let color = YuragiColors::of(&harness.ctx).focus_ring;
    let picture = harness.render().unwrap();
    let scale = harness.ctx.pixels_per_point();
    line(rect, scale).filter(|(point, _)| near(pixel(&picture, *point, scale), color)).count()
}

fn check(harness: &mut AppHarness, title: &str, rect: Rect) {
    let window = harness.ctx.content_rect();
    let outside = rect.expand(YuragiBorders::FOCUS_OUTSET);
    assert!(window.contains_rect(outside), "{title}: the ring is cut at {outside:?}");

    // A loose panel can cover something that is drawn: the person moves it.
    let loose = loose(harness);
    let is_covered = |harness: &AppHarness, one: Rect| {
        is_drawn(harness, one) && loose.iter().any(|panel| panel.intersects(one.expand(8.0)))
    };
    if is_covered(harness, rect) {
        return;
    }
    let pieces = pieces(harness);
    let is_piece =
        |rect: Rect| pieces.iter().any(|piece| piece.center().distance(rect.center()) < 1.0);
    for node in harness.query_all_by(|node| CONTROLS.contains(&node.role())) {
        let other = node.rect();
        // The pieces of a script touch, and the ring goes over all of them.
        if is_piece(rect) && pieces.iter().any(|piece| piece.contains_rect(other)) {
            continue;
        }
        // A dialog or a menu covers the rest on purpose.
        let is_dialog = harness.state().document().question().is_some()
            || harness.state().document().versions().is_some()
            || harness.state().editor().finder().is_some()
            || harness.state().editor().context_menu.is_some()
            || harness.state().editor().curve_editing().is_some()
            || harness.state().editor().from_text().is_some()
            || harness.state().editor().compiling().is_some()
            || harness.state().editor().svg().is_some()
            || harness.state().editor().math().is_some()
            || harness.state().editor().video.is_open
            || harness.state().editor().exporting.is_open
            || harness.state().recording().is_open
            || harness.state().editor().animation_editing().is_some()
            || harness.state().settings().shortcuts().is_some()
            || egui::Popup::is_any_open(&harness.ctx);
        // The points of a figure go over its edge.
        let has_points = harness.state().editor().points().is_some();
        let is_point =
            has_points && other.width().min(rect.width()) <= YuragiCanvas::HANDLE_HIT + 1.0;
        let is_hidden = is_under_a_panel(harness, other) || is_scrolled_away(harness, other);
        // From very far away, the things of a diagram touch. A person gets closer.
        let is_far = harness.state().editor().camera.zoom() < FAR && is_drawn(harness, other);
        // A connector is next to its shapes and to its twin. Its ring goes over
        // them, and the pixels below say if it is seen.
        let is_pair = (is_route(harness, rect) && is_drawn(harness, other))
            || (is_route(harness, other) && is_drawn(harness, rect));
        if is_dialog || is_point || is_hidden || is_far || is_pair || is_covered(harness, other) {
            continue;
        }
        let is_itself = other.center().distance(rect.center()) < 1.0;
        // A button inside a tile, seen from the tile or from the button.
        let contains_it = other.contains_rect(rect) || rect.contains_rect(other);
        assert!(
            is_itself || contains_it || !other.intersects(outside.shrink(0.1)),
            "{title}: the ring is over {:?}",
            node.accesskit_node().label()
        );
    }

    let color = YuragiColors::of(&harness.ctx).focus_ring;
    let picture = harness.render().unwrap();
    let scale = harness.ctx.pixels_per_point();
    for (point, outward) in line(rect, scale) {
        let found = pixel(&picture, point, scale);
        assert!(near(found, color), "{title}: no ring at {point:?}, there is {found:?}");
        let beside = pixel(&picture, point + outward * 2.5, scale);
        let ratio = contrast(found, beside);
        assert!(
            ratio >= GRAPHIC,
            "{title}: the ring has {ratio:.2} beside {beside:?} at {point:?}"
        );
    }
}

/// Where the panels over the canvas are.
fn loose(harness: &AppHarness) -> Vec<Rect> {
    let desk = harness.state().desk();
    let mut loose: Vec<_> =
        desk.at(DeskPlace::Loose).into_iter().map(|kind| desk.loose_frame(kind)).collect();
    for bar in ["yuragi_seek", "yuragi_record", "yuragi_side_card", "yuragi_mini_map"] {
        let bar = egui::Id::unique(bar);
        loose.extend(harness.ctx.memory(|memory| memory.area_rect(bar)));
    }
    loose
}

/// A scroll or a panel hides all of it or a part.
fn is_scrolled_away(harness: &AppHarness, rect: Rect) -> bool {
    harness.ctx.viewport(|viewport| {
        let mut widgets = viewport.prev_pass.widgets.layers().flat_map(|(_, widgets)| widgets);
        widgets.any(|one| {
            let is_it = one.rect.center().distance(rect.center()) < 1.0
                && (one.rect.size() - rect.size()).length() < 1.0;
            let seen = one.interact_rect;
            is_it
                && (seen.height() < one.rect.height() - 1.0
                    || seen.width() < one.rect.width() - 1.0)
        })
    })
}

/// Where the keys of the devices are, that touch too.
fn keys(harness: &AppHarness, diagram: &Diagram) -> Vec<Rect> {
    let devices = diagram.shapes().iter().filter(|shape| shape.chip.is_some());
    let ids = devices.flat_map(|shape| {
        let id = egui::Id::unique(("yuragi_object", shape.id.0)).with("key");
        (0..usize::from(Chip::KEYS)).map(move |index| id.with(index))
    });
    let responses = ids.filter_map(|id| harness.ctx.read_response(id));
    responses.map(|response| response.rect).collect()
}

/// Where the pieces of the scripts are.
fn pieces(harness: &AppHarness) -> Vec<Rect> {
    let editor = harness.state().editor();
    if let Some(player) = editor.player() {
        return keys(harness, player.diagram());
    }
    if !editor.blocks().is_open {
        return Vec::new();
    }
    let mut ids = Vec::new();
    for script in editor.diagram().scripts() {
        ids.push(script.id);
        script.visit(&mut |block| ids.push(block.id));
    }
    let id = |id: ObjectId| egui::Id::unique(("yuragi_object", id.0)).with("piece");
    let responses = ids.into_iter().filter_map(|one| harness.ctx.read_response(id(one)));
    responses.map(|response| response.rect).collect()
}

/// Points in the middle of the ring, every few pixels along its straight
/// sides, each with the way out.
fn line(rect: Rect, scale: f32) -> impl Iterator<Item = (Pos2, egui::Vec2)> {
    let rect = rect.round_to_pixels(scale);
    let ring = rect.expand(YuragiBorders::FOCUS_OFFSET + YuragiBorders::FOCUS_RING / 2.0);
    let corner = YuragiRadius::CONTROL + YuragiBorders::FOCUS_OUTSET;
    // A side shorter than its two corners is straight only in the middle.
    let steps = |from: f32, to: f32| {
        let corner = corner.min((to - from) / 2.0);
        (0..=8).map(move |step| egui::lerp(from + corner..=to - corner, step as f32 / 8.0))
    };
    let across = steps(ring.left(), ring.right()).flat_map(move |x| {
        [(pos2(x, ring.top()), -egui::Vec2::Y), (pos2(x, ring.bottom()), egui::Vec2::Y)]
    });
    let down = steps(ring.top(), ring.bottom()).flat_map(move |y| {
        [(pos2(ring.left(), y), -egui::Vec2::X), (pos2(ring.right(), y), egui::Vec2::X)]
    });
    across.chain(down)
}

fn pixel(picture: &RgbaImage, point: Pos2, scale: f32) -> Color32 {
    let at = |value: f32, most: u32| ((value * scale) as u32).min(most - 1);
    let [r, g, b, _] =
        picture.get_pixel(at(point.x, picture.width()), at(point.y, picture.height())).0;
    Color32::from_rgb(r, g, b)
}

fn near(a: Color32, b: Color32) -> bool {
    a.to_array().iter().zip(b.to_array()).all(|(a, b)| a.abs_diff(b) <= 40)
}

/// Whether it is out of view: a part of the diagram, or of the panel.
fn is_under_a_panel(harness: &AppHarness, rect: Rect) -> bool {
    let editor = harness.state().editor();
    let view = editor.camera.view();
    // A tile of the panel that the scroll hides in part.
    let is_tile = rect.right() < view.left() && rect.height() > YuragiSizes::CONTROL + 1.0;
    // The same in the panel of the selection. The only squares of that size up
    // there are the buttons of the bars.
    let is_square =
        rect.width() < YuragiSizes::CONTROL + 1.0 && rect.height() > YuragiSizes::CONTROL - 1.0;
    let is_property = rect.left() > view.right() && !is_square;
    if (is_tile || is_property) && !(view.top() < rect.top() && rect.bottom() < view.bottom()) {
        return true;
    }
    is_drawn(harness, rect) && !view.contains_rect(rect)
}

/// From here on, what is drawn is too small to be used.
const FAR: f32 = 0.45;

/// It is a shape or the middle of a connector.
fn is_drawn(harness: &AppHarness, rect: Rect) -> bool {
    let editor = harness.state().editor();
    let mut places = editor.diagram().shapes().iter().map(|shape| shape.frame.center());
    places.any(|place| editor.camera.to_screen(place).distance(rect.center()) < 1.0)
        || is_route(harness, rect)
}

/// It is the middle of a connector.
fn is_route(harness: &AppHarness, rect: Rect) -> bool {
    let editor = harness.state().editor();
    let diagram = editor.diagram();
    let lanes = Lanes::of(diagram, |shape| shape.frame);
    let mut middles = diagram.connectors().iter().filter_map(|one| {
        let (from, to) = (diagram.shape(one.from)?, diagram.shape(one.to)?);
        ConnectorRoute::middle(&lanes.route(one, (from, from.frame), (to, to.frame)))
    });
    middles.any(|place| editor.camera.to_screen(place).distance(rect.center()) < 1.0)
}
