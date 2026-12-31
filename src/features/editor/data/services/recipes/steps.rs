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
        Recipe::Own(_) => "0%: size 100%",
    };
    MotionText::read(text).unwrap_or_default()
}
