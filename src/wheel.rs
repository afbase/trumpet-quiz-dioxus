//! The circle of fifths as a clickable wheel: major keys round the outside,
//! their relative minors on the inner ring. Picking a key starts its scale.

use std::f64::consts::TAU;

use dioxus::prelude::*;

use crate::scales::{self, Quality, KEY_COUNT};

// Geometry, in SVG user units.
const SIZE: f64 = 300.0;
const CENTRE: f64 = SIZE / 2.0;
const OUTER_RADIUS: f64 = 146.0;
const RING_RADIUS: f64 = 104.0;
const INNER_RADIUS: f64 = 66.0;

/// Point at `radius` from the centre, `angle` radians clockwise from the top.
fn point(radius: f64, angle: f64) -> (f64, f64) {
    (CENTRE + radius * angle.sin(), CENTRE - radius * angle.cos())
}

/// Angle of the middle of segment `index`.
fn segment_angle(index: usize) -> f64 {
    index as f64 * TAU / KEY_COUNT as f64
}

/// Outline of segment `index` of the ring between `inner` and `outer`.
fn segment_path(index: usize, inner: f64, outer: f64) -> String {
    let half = TAU / KEY_COUNT as f64 / 2.0;
    let (from, to) = (segment_angle(index) - half, segment_angle(index) + half);
    let (x1, y1) = point(outer, from);
    let (x2, y2) = point(outer, to);
    let (x3, y3) = point(inner, to);
    let (x4, y4) = point(inner, from);
    format!(
        "M{x1:.2} {y1:.2}A{outer} {outer} 0 0 1 {x2:.2} {y2:.2}\
         L{x3:.2} {y3:.2}A{inner} {inner} 0 0 0 {x4:.2} {y4:.2}Z"
    )
}

/// What the wheel highlights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playing {
    pub quality: Quality,
    pub index: usize,
    pub step: usize,
    pub total: usize,
}

#[component]
pub fn Wheel(playing: Option<Playing>, on_pick: EventHandler<(Quality, usize)>) -> Element {
    let rings = [
        (Quality::Major, RING_RADIUS, OUTER_RADIUS, 15.0),
        (Quality::Minor, INNER_RADIUS, RING_RADIUS, 12.5),
    ];

    rsx! {
        svg {
            class: "tq-wheel",
            view_box: "0 0 {SIZE} {SIZE}",
            role: "group",
            "aria-label": "Circle of fifths: pick a scale",
            for (quality, inner, outer, font_size) in rings {
                for index in 0..KEY_COUNT {
                    WheelKey {
                        key: "{quality:?}{index}",
                        quality,
                        index,
                        inner,
                        outer,
                        font_size,
                        active: playing.is_some_and(|p| p.quality == quality && p.index == index),
                        on_pick,
                    }
                }
            }
            circle { class: "tq-wheel-hub", cx: CENTRE, cy: CENTRE, r: INNER_RADIUS - 3.0 }
            if let Some(p) = playing {
                text {
                    class: "tq-wheel-hub-name",
                    x: CENTRE,
                    y: CENTRE - 8.0,
                    text_anchor: "middle",
                    dominant_baseline: "central",
                    "{scales::Key::on_circle(p.quality, p.index).name()}"
                }
                text {
                    class: "tq-wheel-hub-step",
                    x: CENTRE,
                    y: CENTRE + 14.0,
                    text_anchor: "middle",
                    dominant_baseline: "central",
                    "note {p.step} of {p.total}"
                }
            } else {
                text {
                    class: "tq-wheel-hub-step",
                    x: CENTRE,
                    y: CENTRE,
                    text_anchor: "middle",
                    dominant_baseline: "central",
                    "Pick a key"
                }
            }
        }
    }
}

#[component]
fn WheelKey(
    quality: Quality,
    index: usize,
    inner: f64,
    outer: f64,
    font_size: f64,
    active: bool,
    on_pick: EventHandler<(Quality, usize)>,
) -> Element {
    let key = scales::Key::on_circle(quality, index);
    let signature = scales::key_signature(index);
    let middle = (inner + outer) / 2.0;
    let (lx, mut ly) = point(middle, segment_angle(index));
    // Majors carry their key signature underneath, so nudge the name up.
    let has_signature = quality == Quality::Major && !signature.is_empty();
    if has_signature {
        ly -= 5.0;
    }
    let (sx, sy) = (lx, ly + 15.0);
    let ring = match quality {
        Quality::Major => "tq-wheel-key--major",
        Quality::Minor => "tq-wheel-key--minor",
    };

    rsx! {
        g {
            class: if active { "tq-wheel-key {ring} tq-wheel-key--active" } else { "tq-wheel-key {ring}" },
            role: "button",
            tabindex: 0,
            "aria-label": "{key.name()}",
            "aria-pressed": "{active}",
            onclick: move |_| on_pick.call((quality, index)),
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                    e.prevent_default();
                    on_pick.call((quality, index));
                }
            },
            path { d: segment_path(index, inner, outer) }
            text {
                x: lx,
                y: ly,
                font_size,
                text_anchor: "middle",
                dominant_baseline: "central",
                "{key.short_name()}"
            }
            if has_signature {
                text {
                    class: "tq-wheel-signature",
                    x: sx,
                    y: sy,
                    text_anchor: "middle",
                    dominant_baseline: "central",
                    "{signature}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_sits_at_the_top_and_f_sharp_at_the_bottom() {
        let (x, y) = point(100.0, segment_angle(0));
        assert!((x - CENTRE).abs() < 1e-9 && (y - (CENTRE - 100.0)).abs() < 1e-9);
        let (x, y) = point(100.0, segment_angle(6));
        assert!((x - CENTRE).abs() < 1e-9 && (y - (CENTRE + 100.0)).abs() < 1e-9);
        // G, one fifth up, is clockwise: right of centre.
        assert!(point(100.0, segment_angle(1)).0 > CENTRE);
    }
}
