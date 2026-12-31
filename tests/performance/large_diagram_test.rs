//! A diagram with thousands of objects. `the_times` measures it:
//! `cargo test --release --test yuragi_tests the_times -- --ignored --nocapture`.

use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Id, Key, Modifiers, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Diagram, DiagramFile, ObjectId, Shape, ShapeKind};

use crate::helpers::{AppHarness, Scene};

/// Rows of shapes, each joined to the next one and to the one below.
fn large(side: u16) -> Diagram {
    let mut diagram = Diagram::default();
    let kinds = [ShapeKind::Rounded, ShapeKind::Diamond, ShapeKind::Cylinder, ShapeKind::Ellipse];
    let mut ids: Vec<ObjectId> = Vec::new();
    for row in 0..side {
        for column in 0..side {
            let place = pos2(f32::from(column) * 220.0, f32::from(row) * 140.0);
            let kind = kinds[usize::from(row + column) % kinds.len()];
            let frame = Rect::from_min_size(place, vec2(144.0, 72.0));
            let id = diagram.add(kind, frame, YuragiSwatch::ALL[usize::from(column) % 7]);
            diagram.shape_mut(id).unwrap().text = format!("Step {row}.{column}");
            ids.push(id);
        }
    }
    for pair in ids.windows(2) {
        diagram.connect(pair[0], pair[1]);
    }
    diagram
}

fn open(diagram: Diagram) -> AppHarness {
    let size = vec2(1440.0, 900.0);
    let mut harness = Scene { size, ..Scene::default() }.open_editor();
    harness.state_mut().editor_mut().replace(diagram);
    harness.run_steps(3);
    harness
}

fn time(name: &str, times: u32, mut work: impl FnMut()) -> Duration {
    let start = Instant::now();
    (0..times).for_each(|_| work());
    let each = start.elapsed() / times;
    println!("{name:<34} {each:>10.2?}");
    each
}

#[test]
#[ignore = "the times only mean something with --release"]
fn the_times() {
    let mut made = Diagram::default();
    time("make 10,000 shapes", 1, || made = large(100));
    let text = serde_json::to_string(&DiagramFile::from_diagram(&made)).unwrap();
    time("write the file", 5, || {
        black_box(serde_json::to_string(&DiagramFile::from_diagram(&made)).unwrap());
    });
    time("read the file", 5, || {
        let file: DiagramFile = serde_json::from_str(&text).unwrap();
        black_box(file.into_draft().unwrap());
    });
    time("copy the diagram", 20, || {
        black_box(made.clone());
    });
    let mut harness = open(made);
    time("a frame, everything in view", 5, || harness.step());
    let output = harness.output();
    let shapes = output.shapes.clone();
    time("its triangles", 5, || {
        black_box(harness.ctx.tessellate(shapes.clone(), 1.0));
    });
    harness.state_mut().editor_mut().camera.reset_zoom();
    harness.step();
    time("a frame at 100 %", 5, || harness.step());
    let id = harness.state().editor().diagram().shapes()[5050].id;
    harness.state_mut().editor_mut().select([id]);
    time("a change", 20, || {
        harness.state_mut().editor_mut().nudge(vec2(8.0, 0.0));
        harness.state_mut().editor_mut().close_step();
    });
    harness.state_mut().editor_mut().select_all();
    harness.step();
    time("a frame with all selected", 3, || harness.step());
}

/// How many objects of the canvas are in this frame.
fn drawn(harness: &AppHarness) -> usize {
    harness.query_all_by(|node| node.label().is_some_and(|name| name.contains("Step "))).count()
}

#[test]
fn only_what_is_in_view_is_drawn() {
    let mut harness = open(large(40));
    harness.state_mut().editor_mut().camera.reset_zoom();
    harness.run_steps(2);
    let near = drawn(&harness);
    assert!((30..300).contains(&near), "{near} of 3199 objects");
}

#[test]
fn tab_reaches_a_shape_out_of_view_and_the_canvas_goes_to_it() {
    let mut harness = open(large(40));
    harness.state_mut().editor_mut().camera.reset_zoom();
    harness.run_steps(2);
    let shapes = harness.state().editor().diagram().shapes().to_vec();
    harness.ctx.memory_mut(|memory| memory.request_focus(object(&shapes[0])));
    harness.run_steps(2);
    for shape in &shapes[1..30] {
        harness.key_press(Key::Tab);
        harness.run_steps(3);
        let focused = harness.ctx.memory(egui::Memory::focused);
        assert_eq!(focused, Some(object(shape)), "{}", shape.text);
        let camera = harness.state().editor().camera;
        assert!(camera.view().contains_rect(camera.rect_to_screen(shape.frame)), "{}", shape.text);
    }
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run_steps(3);
    let focused = harness.ctx.memory(egui::Memory::focused);
    assert_eq!(focused, Some(object(&shapes[28])));
}

fn object(shape: &Shape) -> Id {
    Id::unique(("yuragi_object", shape.id.0))
}

#[test]
fn a_copy_shares_what_did_not_change() {
    let mut diagram = large(3);
    let before = diagram.clone();
    let id = diagram.shapes()[4].id;
    diagram.shape_mut(id).unwrap().text.push('!');
    let pairs = before.shapes().iter().zip(diagram.shapes());
    let shared = pairs.filter(|(one, two)| Arc::ptr_eq(one, two)).count();
    assert_eq!(shared, 8);
    assert_ne!(before, diagram);
    assert_eq!(before.shape(id).unwrap().text, "Step 1.1");
}

#[test]
fn a_shape_is_found_after_the_order_changes() {
    let mut diagram = large(4);
    let ids: Vec<_> = diagram.shapes().iter().map(|shape| shape.id).collect();
    diagram.bring_to_front(&ids[..3]);
    diagram.remove(&ids[5..8]);
    diagram.send_to_back(&ids[9..10]);
    for shape in diagram.shapes() {
        assert_eq!(diagram.shape(shape.id), Some(shape.as_ref()));
    }
    assert!(diagram.shape(ids[6]).is_none());
    assert_eq!(diagram.shapes().len(), 13);
}
