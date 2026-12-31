use egui::vec2;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{
    Animation, MotionProblemKind as Kind, MotionText, OwnAnimation, Pose, Recipe, Step, steps_of,
};

fn own(text: &str) -> OwnAnimation {
    OwnAnimation { name: "Mine".into(), steps: MotionText::read(text).unwrap() }
}

fn problem(text: &str) -> (usize, Kind) {
    let problems = MotionText::read(text).unwrap_err();
    assert_eq!(problems.len(), 1, "{problems:?}");
    (problems[0].line, problems[0].kind.clone())
}

#[test]
fn it_reads_what_a_person_writes() {
    let text = "# The jump of a cat\n0%: ancho 130%, alto 80%\n\nal 30%: gira 5°, curva suave\n\
                100%: tamaño 100% gira 0 opacidad 100% curva (0.3, 1.5, 0.6, 1)";
    let steps = MotionText::read(text).unwrap();
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0].pose.scale, vec2(1.3, 0.8));
    assert_eq!(steps[1].pose.scale, vec2(1.3, 0.8), "what is not said stays");
    assert!((steps[1].pose.turn - 5.0_f32.to_radians()).abs() < 1e-5);
    assert_eq!(steps[2].pose, Pose::STILL);
    assert_eq!(steps[2].curve, YuragiCurve::new([0.3, 1.5], [0.6, 1.0]));
}

#[test]
fn every_language_is_read_and_capitals_and_accents_do_not_matter() {
    let spanish = MotionText::read("50%: TAMANO 50%, Opacidad 20%, curva rebasa").unwrap();
    let english = MotionText::read("at 50%: size 50%, opacity 20%, curve past").unwrap();
    assert_eq!(spanish, english);
}

#[test]
fn what_is_written_reads_the_same() {
    for language in AppLanguage::ALL {
        for recipe in Recipe::ALL {
            let steps = steps_of(recipe);
            let text = MotionText::write(&steps, language.texts());
            let again = MotionText::read(&text).unwrap();
            assert_eq!(steps.len(), again.len());
            for (one, two) in steps.iter().zip(&again) {
                let far = one.pose.numbers().into_iter().zip(two.pose.numbers());
                assert!(far.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) < 1e-3, "{text}");
                assert_eq!((one.at, one.curve), (two.at, two.curve), "{text}");
            }
        }
    }
}

#[test]
fn a_mistake_says_its_line_and_the_word_that_was_meant() {
    assert_eq!(problem("ancho 30%").1, Kind::NoColon);
    assert_eq!(problem("").1, Kind::Empty);
    let near = |word: &str| Some(word.to_owned());
    let (line, kind) = problem("0%: ancho 30%\n50%: anho 20%");
    assert_eq!((line, kind), (2, Kind::Unknown("anho".into(), near("ancho"))));
    let (_, kind) = problem("0%: purple 30%");
    assert_eq!(kind, Kind::Unknown("purple".into(), None));
    assert_eq!(problem("0%: gira").1, Kind::NoNumber("gira".into()));
    assert_eq!(problem("0%: gira mucho").1, Kind::NoNumber("gira".into()));
    assert_eq!(problem("0%: opacidad 120%").1, Kind::TooFar("opacidad".into()));
    assert_eq!(problem("0%: x inf").1, Kind::NoNumber("x".into()));
    assert_eq!(problem("140%: x 1%").1, Kind::TooFar("140%".into()));
    assert_eq!(problem("50%: x 1%\n20%: x 2%"), (2, Kind::Order));
    assert_eq!(problem("0%: curva 0.1 0.2").1, Kind::NoNumber("curva".into()));
    assert_eq!(problem("0%: curva suabe").1, Kind::Unknown("suabe".into(), near("suave")));
    let many: String = (0..70).map(|at| format!("{at}%: x {at}%\n")).collect();
    let problems = MotionText::read(&many).unwrap_err();
    assert_eq!((problems[0].line, problems[0].kind.clone()), (65, Kind::TooMany));
}

#[test]
fn between_two_steps_it_goes_little_by_little() {
    let own = own("20%: x 100%, curve constant\n80%: x 0%, y 100%, curve constant");
    assert_eq!(own.pose(0.0), Pose::STILL);
    assert!((own.pose(0.1).offset.x - 0.5).abs() < 0.01, "it comes from rest");
    assert!((own.pose(0.5).offset - vec2(0.5, 0.5)).length() < 0.01);
    assert_eq!(own.pose(1.0), Pose::STILL, "and it ends at rest");
    let mut last = own.pose(0.0).offset;
    for moment in 1..=200_u8 {
        let now = own.pose(f32::from(moment) / 200.0).offset;
        assert!((now - last).length() < 0.05);
        last = now;
    }
}

#[test]
fn the_steps_of_a_recipe_look_like_it() {
    for recipe in Recipe::ALL {
        let steps = steps_of(recipe);
        let own = OwnAnimation { name: String::new(), steps };
        assert!(own.is_right(), "{recipe:?}");
        assert!(!own.flashes(0.8), "{recipe:?}");
        let animation = Animation { curve: YuragiCurve::LINEAR, ..Animation::new(recipe, 1.0) };
        for moment in [0.0, 0.1, 0.25, 0.5, 0.9] {
            let (one, two) = (Pose::of(&animation, moment), own.pose(moment));
            let far = (one.offset - two.offset).length();
            assert!(far < 0.35, "{recipe:?} at {moment}: {one:?} and {two:?}");
        }
    }
}

#[test]
fn what_flashes_too_fast_is_told() {
    let text: String = (0..=10)
        .map(|index| {
            format!("{}%: opacity {}%\n", index * 10, if index % 2 == 0 { 100 } else { 0 })
        })
        .collect();
    let own = own(&text);
    assert!(own.flashes(1.0));
    assert!(!own.flashes(4.0), "slowly it is safe");
}

#[test]
fn a_step_out_of_order_is_not_right() {
    let step = |at| Step { at, pose: Pose::STILL, curve: Step::CURVE };
    let own = |steps| OwnAnimation { name: String::new(), steps };
    assert!(!own(vec![step(0.5), step(0.2)]).is_right());
    assert!(!own(vec![]).is_right());
    assert!(!own(vec![step(f32::NAN)]).is_right());
}
