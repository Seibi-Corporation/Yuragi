//! The recipes written in the language of animations, to start one from them.

use super::super::super::models::{OwnAnimation, Recipe};
use super::super::MotionText;

/// A recipe as an animation of a person, to change it. The ones that tremble have their main moments.
#[must_use]
pub fn copy_of(recipe: Recipe) -> OwnAnimation {
    let text = match recipe {
        Recipe::Fade => "0%: opacity 0%\n100%: opacity 100%, curve constant",
        Recipe::Pop => "0%: size 40%, opacity 0%\n45%: size 110%, opacity 100%\n100%: size 100%",
        Recipe::Slide => "0%: x -100%, opacity 0%\n100%: x 0%, opacity 100%, curve out",
        Recipe::Drop => {
            "0%: y -150%\n50%: y 0%, curve in\n65%: y -37%, curve out\n80%: y 0%, curve in\n\
             90%: y -9%, curve out\n100%: y 0%, curve in"
        }
        Recipe::Jelly => {
            "0%: size 100%\n8%: width 125%, height 75%\n25%: width 83%, height 117%\n\
             42%: width 110%, height 90%\n58%: width 95%, height 105%\n\
             75%: width 102%, height 98%\n100%: size 100%"
        }
        Recipe::Pulse => "0%: size 100%\n50%: size 118%\n100%: size 100%",
        Recipe::Shake => {
            "0%: x 0%\n6%: x 11%\n19%: x -10%\n31%: x 8%\n44%: x -7%\n56%: x 5%\n69%: x -4%\n\
             81%: x 2%\n100%: x 0%"
        }
        Recipe::Spin => "0%: turn 0\n100%: turn 360",
        Recipe::Flip => {
            "0%: width 100%\n25%: width 2%, curve in\n50%: width 100%, curve out\n\
             75%: width 2%, curve in\n100%: width 100%, curve out"
        }
        Recipe::Blink => {
            "0%: opacity 100%\n25%: opacity 15%\n50%: opacity 100%\n75%: opacity 15%\n\
             100%: opacity 100%"
        }
        Recipe::Bounce => {
            "0%: y 0%\n17%: y -70%, curve out\n33%: y 0%, width 104%, height 96%, curve in\n\
             50%: y -32%, curve out\n67%: y 0%, curve in\n83%: y -14%, curve out\n\
             100%: y 0%, curve in"
        }
        Recipe::Swing => {
            "0%: turn 0\n8%: turn 23, x -19%\n25%: turn -17, x 14%\n42%: turn 11, x -10%\n\
             58%: turn -7, x 6%\n75%: turn 3, x -3%\n100%: turn 0, x 0%"
        }
        Recipe::Heartbeat => {
            "0%: size 100%\n14%: size 124%\n25%: size 104%\n36%: size 112%\n50%: size 100%\n\
             64%: size 124%\n75%: size 104%\n86%: size 112%\n100%: size 100%"
        }
        Recipe::Tada => {
            "0%: size 100%\n10%: size 95%\n19%: size 112%, turn -4\n31%: size 118%, turn 6\n\
             44%: size 121%, turn -7\n56%: size 121%, turn 7\n69%: size 118%, turn -6\n\
             81%: size 112%, turn 4\n100%: size 100%, turn 0"
        }
        Recipe::Rise => "0%: y 80%, opacity 0%\n50%: y 10%, opacity 100%, curve out\n100%: y 0%",
        Recipe::Zoom => {
            "0%: size 300%, opacity 0%\n60%: size 113%, opacity 100%, curve out\n100%: size 100%"
        }
        Recipe::Whirl => {
            "0%: x 140%, size 20%, turn -360, opacity 0%\n\
             12%: x 79%, y -74%, size 38%, turn -279, opacity 36%\n\
             25%: x 0%, y -79%, size 55%, turn -200, opacity 75%\n\
             37%: x -38%, y -41%, size 68%, turn -143, opacity 100%\n\
             50%: x -35%, y 0%, size 80%, turn -90, opacity 100%\n\
             75%: x 0%, y 9%, size 95%, turn -22\n100%: x 0%, y 0%, size 100%, turn 0"
        }
        Recipe::Tumble => {
            "0%: x -200%, turn -360, opacity 0%\n25%: x -112%, turn -202, opacity 75%\n\
             50%: x -50%, turn -90, opacity 100%\n75%: x -12%, turn -22\n100%: x 0%, turn 0"
        }
        Recipe::Nod => {
            "0%: y 0%\n15%: y 7%\n25%: y 0%\n37%: y -15%\n50%: y 0%\n63%: y 15%\n75%: y 0%\n\
             85%: y -7%\n100%: y 0%"
        }
        Recipe::Wobble => {
            "0%: x 0%\n10%: x 19%, turn 7\n30%: x -14%, turn -5\n50%: x 10%, turn 3.5\n\
             70%: x -5%, turn -2\n90%: x 1%, turn 0.5\n100%: x 0%, turn 0"
        }
        Recipe::Float => {
            "0%: y 0%\n25%: y -21%, x 0%\n50%: y -30%, x 0%\n75%: y -21%, x 0%\n100%: y 0%"
        }
        Recipe::Stretch => {
            "0%: size 100%\n20%: width 73%, height 134%\n50%: size 100%\n\
             72%: width 110%, height 87%\n100%: size 100%"
        }
        Recipe::Trick(_) | Recipe::Own(_) | Recipe::Use => "0%: size 100%",
    };
    MotionText::read(text).unwrap_or_default()
}
