//! Trumpet fingering flash cards.
//!
//! A note is shown on a treble staff for three seconds, then its fingering is
//! shown underneath for three seconds, then the next note takes its place,
//! forever. The notes are either picked at random from the whole chart, or
//! taken from the major or minor scales of the circle of fifths, picked on a
//! wheel and then repeated, followed round the circle, or shuffled.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

mod glyphs;
mod notes;
mod quiz;
mod scales;
mod wheel;

use notes::{Accidental, Note};
use quiz::{Mode, Order, Quiz, Settings};
use scales::Signature;
use wheel::{Playing, Wheel};

/// Id of the element the app mounts into. Pages that embed the quiz provide a
/// `<div>` with this id.
const ROOT_ID: &str = "trumpet-quiz-root";

/// How long each half of a card (note alone, then note with valves) lasts.
const PHASE_MS: u32 = 3_000;

// Inlined rather than linked with `asset!`: asset URLs are absolute, which
// breaks when the build output is copied into a page at some other path.
const CSS: &str = include_str!("style.css");

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(dioxus::web::Config::new().rootname(ROOT_ID))
        .launch(App);
}

fn random() -> f64 {
    js_sys::Math::random()
}

const MODES: [(Mode, &str); 2] = [(Mode::AnyNote, "Any note"), (Mode::Scales, "Scales")];

const ORDERS: [(Order, &str); 3] = [
    (Order::Repeat, "This key"),
    (Order::Circle, "In order"),
    (Order::Random, "Random"),
];

#[component]
fn App() -> Element {
    let mut settings = use_signal(Settings::default);
    let mut quiz = use_signal(|| Quiz::new(Settings::default(), random));
    let mut revealed = use_signal(|| false);
    // Counts cards, so the timer bar restarts whenever a new one starts.
    let mut card_number = use_signal(|| 0_u32);

    // Reading `settings` here restarts the quiz whenever they are written.
    use_resource(move || {
        let current = settings();
        async move {
            if quiz.peek().settings() != current || *card_number.peek() > 0 {
                quiz.set(Quiz::new(current, random));
                revealed.set(false);
                *card_number.write() += 1;
            }
            loop {
                TimeoutFuture::new(PHASE_MS).await;
                revealed.set(true);
                *card_number.write() += 1;
                TimeoutFuture::new(PHASE_MS).await;
                revealed.set(false);
                quiz.write().advance(random);
                *card_number.write() += 1;
            }
        }
    });

    // Only write real changes: any write restarts the timing loop.
    let mut change = move |update: &dyn Fn(&mut Settings)| {
        let mut next = *settings.peek();
        update(&mut next);
        if next != *settings.peek() {
            settings.set(next);
        }
    };

    let card = quiz.read().card().clone();
    let current = settings();
    let playing = card.scale.as_ref().map(|p| Playing {
        quality: p.key.quality,
        index: p.index,
        step: p.step,
        total: p.total,
    });
    let timer_class = if revealed() {
        "tq-timer tq-timer--answer"
    } else {
        "tq-timer tq-timer--question"
    };

    rsx! {
        style { {CSS} }
        div { class: "tq",
            div { class: "tq-controls",
                div { class: "tq-choices", role: "group", aria_label: "What to practise",
                    for (mode, label) in MODES {
                        button {
                            class: "tq-choice",
                            r#type: "button",
                            aria_pressed: current.mode == mode,
                            onclick: move |_| change(&|s| s.mode = mode),
                            "{label}"
                        }
                    }
                }
                if current.mode == Mode::Scales {
                    div { class: "tq-choices", role: "group", aria_label: "Order of the scales",
                        for (order, label) in ORDERS {
                            button {
                                class: "tq-choice",
                                r#type: "button",
                                aria_pressed: current.order == order,
                                onclick: move |_| change(&|s| s.order = order),
                                "{label}"
                            }
                        }
                    }
                }
            }
            if current.mode == Mode::Scales {
                Wheel {
                    playing,
                    // Always a write, so picking the scale already playing
                    // starts it again from the bottom.
                    on_pick: move |(quality, index)| {
                        let mut s = settings.write();
                        s.quality = quality;
                        s.start = index;
                    },
                }
            }
            Staff {
                note: card.note,
                signature: card.scale.as_ref().map(|p| Signature::on_circle(p.index)),
            }
            Answer { note: card.note, revealed: revealed() }
            for n in [card_number()] {
                div { key: "{n}", class: timer_class }
            }
        }
    }
}

// Staff geometry, in SVG user units.
const VIEW_WIDTH: f64 = 300.0;
const VIEW_HEIGHT: f64 = 156.0;
/// Distance between two staff lines.
const STAFF_SPACE: f64 = 12.0;
/// y of the bottom staff line (E4).
const BOTTOM_LINE_Y: f64 = 96.0;
const STAFF_LEFT: f64 = 16.0;
const STAFF_RIGHT: f64 = VIEW_WIDTH - 16.0;
const CLEF_X: f64 = 26.0;
/// x of the centre of the notehead.
const NOTE_X: f64 = 174.0;
/// x where a key signature starts, just right of the clef.
const SIGNATURE_X: f64 = CLEF_X + glyphs::G_CLEF_WIDTH * GLYPH_SCALE + 6.0;
/// Space between the accidentals of a key signature.
const SIGNATURE_GAP: f64 = 2.5;
/// Gap between an accidental and the notehead.
const ACCIDENTAL_GAP: f64 = 5.0;
/// How far a ledger line sticks out on each side of the notehead.
const LEDGER_OVERHANG: f64 = 5.0;
const GLYPH_SCALE: f64 = STAFF_SPACE / glyphs::UNITS_PER_STAFF_SPACE;

/// y of a staff position (half staff-spaces above the bottom line).
fn staff_y(position: i32) -> f64 {
    BOTTOM_LINE_Y - f64::from(position) * STAFF_SPACE / 2.0
}

/// Transform placing a glyph's origin at `(x, y)`, scaled to the staff. Font
/// outlines have y pointing up, hence the flip.
fn glyph_transform(x: f64, y: f64) -> String {
    format!("translate({x} {y}) scale({GLYPH_SCALE} -{GLYPH_SCALE})")
}

fn accidental_glyph(accidental: Accidental) -> Option<(&'static str, f64)> {
    match accidental {
        Accidental::Natural => None,
        Accidental::Sharp => Some((glyphs::SHARP, glyphs::SHARP_WIDTH * GLYPH_SCALE)),
        Accidental::Flat => Some((glyphs::FLAT, glyphs::FLAT_WIDTH * GLYPH_SCALE)),
    }
}

/// A treble staff with one note on it, after the key signature if there is
/// one. Accidentals the signature already gives are not repeated on the note.
#[component]
fn Staff(note: Note, signature: Option<Signature>) -> Element {
    let y = staff_y(note.staff_position());
    let head_width = glyphs::WHOLE_NOTE_WIDTH * GLYPH_SCALE;
    let head_left = NOTE_X - head_width / 2.0;

    let accidental = if signature.is_some_and(|s| s.covers(&note)) {
        None
    } else {
        accidental_glyph(note.accidental)
    }
    .map(|(path, width)| (path, head_left - ACCIDENTAL_GAP - width));

    // (glyph, x, y) for each accidental of the key signature.
    let signature_glyphs: Vec<(&str, f64, f64)> = signature
        .and_then(|s| accidental_glyph(s.accidental).map(|glyph| (s, glyph)))
        .map(|(s, (path, width))| {
            s.accidentals()
                .iter()
                .enumerate()
                .map(|(i, &(_, position))| {
                    let x = SIGNATURE_X + i as f64 * (width + SIGNATURE_GAP);
                    (path, x, staff_y(position))
                })
                .collect()
        })
        .unwrap_or_default();

    rsx! {
        svg {
            class: "tq-staff",
            view_box: "0 0 {VIEW_WIDTH} {VIEW_HEIGHT}",
            role: "img",
            "aria-label": "A note on a treble clef staff",
            // The five lines of the staff, bottom to top.
            for line in 0..5 {
                line {
                    x1: STAFF_LEFT,
                    x2: STAFF_RIGHT,
                    y1: staff_y(line * 2),
                    y2: staff_y(line * 2),
                    stroke_width: 1.0,
                }
            }
            // The G clef curls around the G line, second from the bottom.
            path { d: glyphs::G_CLEF, transform: glyph_transform(CLEF_X, staff_y(2)) }
            for (path, x, y) in signature_glyphs {
                path { d: path, transform: glyph_transform(x, y) }
            }
            for position in note.ledger_lines() {
                line {
                    x1: head_left - LEDGER_OVERHANG,
                    x2: head_left + head_width + LEDGER_OVERHANG,
                    y1: staff_y(position),
                    y2: staff_y(position),
                    stroke_width: 1.5,
                }
            }
            if let Some((path, x)) = accidental {
                path { d: path, transform: glyph_transform(x, y) }
            }
            path { d: glyphs::WHOLE_NOTE, transform: glyph_transform(head_left, y) }
        }
    }
}

/// The note's name and fingering. Always laid out, so the card keeps its size,
/// but invisible (and hidden from assistive tech) until `revealed`.
#[component]
fn Answer(note: Note, revealed: bool) -> Element {
    rsx! {
        div {
            class: if revealed { "tq-answer tq-answer--shown" } else { "tq-answer tq-answer--hidden" },
            aria_hidden: !revealed,
            p { class: "tq-name", "{note.name()}" }
            ul { class: "tq-valves", aria_hidden: true,
                for (number, down) in (1..=3).zip(note.valves()) {
                    li {
                        class: if down { "tq-valve tq-valve--down" } else { "tq-valve" },
                        "{number}"
                    }
                }
            }
            p { class: "tq-fingering", "{note.fingering_text()}" }
        }
    }
}
