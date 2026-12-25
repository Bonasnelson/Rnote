//! A drawing made of pen strokes: kept as SVG, or read as handwriting. Only
//! numbers come from the screen, so a drawing cannot carry anything else.

use std::fmt::Write;

use windows::{
    Foundation::{Collections::IIterable, Point},
    UI::Input::Inking::{
        InkRecognitionTarget, InkRecognizerContainer, InkStrokeBuilder, InkStrokeContainer,
    },
};

use crate::contract::EngineError;

/// One line of the pen, as x and y in screen points from the top left.
pub(crate) type Stroke = Vec<[f32; 2]>;

const MOST_STROKES: usize = 2_000;
const MOST_POINTS: usize = 100_000;
const FARTHEST: f32 = 20_000.0;
/// Free space around the drawing.
const EDGE: f32 = 8.0;

fn refused(message: impl Into<String>) -> EngineError {
    EngineError::Other {
        message: message.into(),
    }
}

fn check(strokes: &[Stroke]) -> Result<(), EngineError> {
    if strokes.iter().all(Vec::is_empty) {
        return Err(refused("Nothing is drawn yet."));
    }
    if strokes.len() > MOST_STROKES || strokes.iter().map(Vec::len).sum::<usize>() > MOST_POINTS {
        return Err(refused("The drawing is too large."));
    }
    // Also false for a number that is not one.
    let inside = |n: f32| (0.0..=FARTHEST).contains(&n);
    if !strokes
        .iter()
        .flatten()
        .all(|&[x, y]| inside(x) && inside(y))
    {
        return Err(refused("The drawing has a point outside the pad."));
    }
    Ok(())
}

/// The strokes as a picture: black on white, so it reads in a dark window too.
pub(crate) fn svg(strokes: &[Stroke]) -> Result<String, EngineError> {
    check(strokes)?;
    let points = || strokes.iter().flatten();
    let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
        points()
            .map(|point| point[axis])
            .reduce(pick)
            .unwrap_or_default()
    };
    let (left, top) = (edge(0, f32::min) - EDGE, edge(1, f32::min) - EDGE);
    let width = edge(0, f32::max) + EDGE - left;
    let height = edge(1, f32::max) + EDGE - top;
    let mut path = String::new();
    for stroke in strokes {
        for (number, [x, y]) in stroke.iter().enumerate() {
            let step = if number == 0 { 'M' } else { 'L' };
            let _ = write!(path, "{step}{:.1} {:.1}", x - left, y - top);
        }
        // A single point draws a dot.
        if stroke.len() == 1 {
            path.push_str("l0 0");
        }
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" \
         viewBox=\"0 0 {width:.1} {height:.1}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\n\
         <path fill=\"none\" stroke=\"#000\" stroke-width=\"2\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\" d=\"{path}\"/>\n</svg>\n"
    ))
}

/// The words Windows reads in the strokes. Does not need the engine.
pub fn read(strokes: &[Stroke]) -> Result<String, EngineError> {
    check(strokes)?;
    // shortcut: the words come back on one line, split by line when asked for.
    let words = recognize(strokes).map_err(|error| {
        refused(format!(
            "The handwriting could not be read. {}",
            error.message()
        ))
    })?;
    if words.is_empty() {
        return Err(refused("No words were found in the drawing."));
    }
    Ok(words.join(" "))
}

fn recognize(strokes: &[Stroke]) -> windows::core::Result<Vec<String>> {
    let builder = InkStrokeBuilder::new()?;
    let drawn = InkStrokeContainer::new()?;
    for stroke in strokes.iter().filter(|stroke| !stroke.is_empty()) {
        let points: Vec<Point> = stroke.iter().map(|&[x, y]| Point { X: x, Y: y }).collect();
        drawn.AddStroke(&builder.CreateStroke(&IIterable::<Point>::from(points))?)?;
    }
    InkRecognizerContainer::new()?
        .RecognizeAsync(&drawn, InkRecognitionTarget::All)?
        .join()?
        .into_iter()
        .map(|word| Ok(word.GetTextCandidates()?.GetAt(0)?.to_string_lossy()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "HELLO" in block capitals, each stroke given by its corners.
    fn hello() -> Vec<Stroke> {
        let letters: [&[(f32, f32)]; 10] = [
            &[(0., 0.), (0., 60.)],
            &[(30., 0.), (30., 60.)],
            &[(0., 30.), (30., 30.)],
            &[(50., 0.), (50., 60.)],
            &[(50., 0.), (80., 0.)],
            &[(50., 30.), (75., 30.)],
            &[(50., 60.), (80., 60.)],
            &[(100., 0.), (100., 60.), (128., 60.)],
            &[(145., 0.), (145., 60.), (173., 60.)],
            &[
                (205., 0.),
                (192., 10.),
                (190., 30.),
                (192., 50.),
                (205., 60.),
                (218., 50.),
                (220., 30.),
                (218., 10.),
                (205., 0.),
            ],
        ];
        letters
            .iter()
            .map(|corners| {
                corners
                    .windows(2)
                    .flat_map(|pair| {
                        (0..=10).map(move |step| {
                            let at = |from: f32, to: f32| from + (to - from) * step as f32 / 10.;
                            [
                                40. + at(pair[0].0, pair[1].0),
                                40. + at(pair[0].1, pair[1].1),
                            ]
                        })
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn strokes_become_a_picture_cut_to_the_drawing() {
        let drawn = svg(&[vec![[10., 20.], [30., 25.5]], vec![[20., 40.]]]).unwrap();
        assert!(
            drawn.contains("width=\"36\" height=\"36\""),
            "the size is wrong in {drawn}"
        );
        assert!(
            drawn.contains("d=\"M8.0 8.0L28.0 13.5M18.0 28.0l0 0\""),
            "{drawn}"
        );
    }

    #[test]
    fn an_empty_or_impossible_drawing_is_refused() {
        for strokes in [
            vec![],
            vec![vec![]],
            vec![vec![[f32::NAN, 1.]]],
            vec![vec![[-1., 1.]]],
            vec![vec![[1., 1e9]]],
            vec![vec![[1., 1.]; MOST_POINTS + 1]],
            vec![vec![[1., 1.]]; MOST_STROKES + 1],
        ] {
            assert!(svg(&strokes).is_err());
            assert!(read(&strokes).is_err());
        }
    }

    #[test]
    fn reads_handwriting() {
        assert_eq!(read(&hello()).unwrap().to_uppercase(), "HELLO");
    }
}
