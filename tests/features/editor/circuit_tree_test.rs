//! The tree of circuits in the panel.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{CircuitKind, circuit};

use crate::helpers::Scene;

#[test]
fn a_branch_opens_and_closes_and_says_so() {
    let texts = AppLanguage::Spanish.texts();
    let mut harness = Scene { language: AppLanguage::Spanish, ..Scene::default() }.open_circuits();
    let is_open = |harness: &crate::helpers::AppHarness, name: &str| {
        let fold = harness.get_by_role_and_label(Role::Button, name);
        fold.accesskit_node().data().is_expanded().unwrap()
    };
    assert!(is_open(&harness, texts.circuits_group_gates));
    assert!(!is_open(&harness, texts.circuits_group_sums));
    assert!(harness.query_by_label(texts.circuits_kind_adder).is_none());
    harness.get_by_label(texts.circuits_group_sums).scroll_to_me();
    harness.run();
    harness.get_by_label(texts.circuits_group_sums).click();
    harness.run();
    assert!(is_open(&harness, texts.circuits_group_sums));
    assert!(harness.query_by_label(texts.circuits_kind_adder).is_some());
}

#[test]
fn what_is_looked_for_is_found_in_any_branch_and_opens_loose() {
    let texts = AppLanguage::Spanish.texts();
    let mut harness = Scene { language: AppLanguage::Spanish, ..Scene::default() }.open_circuits();
    let before = harness.state().editor().diagram().shapes().len();
    harness.state_mut().editor_mut().circuit_tree.search = "uart".to_owned();
    harness.run();
    assert!(harness.query_by_label(texts.circuits_group_gates).is_none());
    harness.get_by_label(texts.circuits_kind_uart).scroll_to_me();
    harness.run();
    harness.get_by_label(texts.circuits_kind_uart).click();
    harness.run();
    let shapes = harness.state().editor().diagram().shapes();
    let count = circuit(CircuitKind::Uart).unwrap().shapes().len();
    assert_eq!(shapes.len(), before + count);
    assert!(shapes.iter().all(|shape| shape.group.is_none()), "each piece goes alone");
    harness.state_mut().editor_mut().circuit_tree.search = "zzz".to_owned();
    harness.run();
    assert!(harness.query_by_label(texts.circuits_none).is_some());
}
