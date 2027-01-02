//! Another part of `focus_ring_test`, so that all can go at the same time.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn what_goes_in_order_shows_its_ring() {
    walk(Scene::open_arranged, 102);
}

#[test]
fn every_story_shows_its_ring() {
    walk(Scene::open_stories, 121);
}

#[test]
fn the_buttons_of_a_story_show_their_ring() {
    // Stop, back, play and next.
    walk(Scene::open_story_in_use, 4);
}

#[test]
fn every_card_of_a_technology_shows_its_ring() {
    walk(Scene::open_techs, 70);
}

#[test]
fn every_sum_shows_its_ring() {
    // 21 of the bars and the panel, 15 to add, 21 of the ALU and the 15 parts.
    walk(Scene::open_sums, 89);
}

#[test]
fn every_figure_of_uml_shows_its_ring() {
    walk(Scene::open_uml, 82);
}

#[test]
fn the_compiler_shows_its_ring() {
    // The program, the three steps, what is seen, and the three buttons.
    walk(Scene::open_compiler, 8);
    walk(Scene::open_compiler_orders, 8);
    // Without the two that use it.
    walk(Scene::open_wrong_compiler, 6);
}

#[test]
fn every_electric_part_shows_its_ring() {
    // 21 of the bars and the panel, 21 to add, 20 of the transistor and the 10
    // parts.
    walk(Scene::open_electric, 89);
}

#[test]
fn the_versions_show_their_ring() {
    // Three of them, how it was, and two buttons.
    walk(Scene::open_versions, 6);
}

#[test]
fn a_formula_shows_its_ring() {
    // The text, the 14 signs, how it is seen, the six examples, and two buttons.
    walk(Scene::open_math, 24);
    walk(Scene::open_wrong_math, 23);
}

#[test]
fn a_mind_map_shows_its_ring() {
    // Without one selected: there, the key that walks adds a branch.
    walk(Scene::open_ideas, 65);
}

#[test]
fn the_lanes_show_their_ring() {
    walk(Scene::open_lane, 94);
}

#[test]
fn a_figure_that_opens_a_page_shows_its_ring() {
    walk(Scene::open_links, 86);
}

#[test]
fn the_list_of_the_checker_shows_its_ring() {
    walk(Scene::open_review_apart, 51);
}

#[test]
fn the_live_data_shows_its_ring() {
    walk(Scene::open_live_table, 55);
}

#[test]
fn the_plan_shows_its_ring() {
    walk(Scene::open_plan, 91);
}
