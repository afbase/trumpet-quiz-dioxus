//! What the quiz shows next, for each mode.

use crate::notes::{self, Note};
use crate::scales::{self, Key, Quality, KEY_COUNT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Any note on the chart, at random.
    AnyNote,
    /// Scales round the circle of fifths, played up and down note by note.
    Scales,
}

/// Which scales follow the one picked on the wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// The picked scale, over and over.
    Repeat,
    /// Clockwise round the circle of fifths from the picked scale.
    Circle,
    /// The picked scale, then every key once per round, shuffled.
    Random,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    /// Scale modes: which ring of the wheel, and which key on it to start
    /// from (an index round the circle, 0 being C major or A minor).
    pub quality: Quality,
    pub start: usize,
    pub order: Order,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::AnyNote,
            quality: Quality::Major,
            start: 0,
            order: Order::Circle,
        }
    }
}

/// Where a card sits in a scale, for the wheel.
#[derive(Clone, Debug, PartialEq)]
pub struct ScaleProgress {
    pub key: Key,
    /// Index of the key round the circle.
    pub index: usize,
    /// 1-based position of the note in the scale.
    pub step: usize,
    pub total: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub note: Note,
    pub scale: Option<ScaleProgress>,
}

/// Hands out cards one at a time.
pub struct Quiz {
    settings: Settings,
    card: Card,
    /// Scale modes: circle indices for this round, the one being played, and
    /// the notes of its scale.
    keys: Vec<usize>,
    key_index: usize,
    scale: Vec<Note>,
    note_index: usize,
}

impl Quiz {
    pub fn new(settings: Settings, mut random: impl FnMut() -> f64) -> Self {
        let mut quiz = Quiz {
            settings,
            card: Card {
                note: Note::spell(notes::LOWEST, false),
                scale: None,
            },
            keys: Vec::new(),
            key_index: 0,
            scale: Vec::new(),
            note_index: 0,
        };
        match settings.mode {
            Mode::AnyNote => quiz.card.note = notes::pick(None, random(), random()),
            Mode::Scales => {
                quiz.keys = quiz.first_round(&mut random);
                quiz.start_scale();
            }
        }
        quiz
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn card(&self) -> &Card {
        &self.card
    }

    /// Move on to the next card.
    pub fn advance(&mut self, mut random: impl FnMut() -> f64) {
        match self.settings.mode {
            Mode::AnyNote => {
                self.card.note = notes::pick(Some(self.card.note.midi), random(), random());
            }
            Mode::Scales => {
                self.note_index += 1;
                if self.note_index == self.scale.len() {
                    self.key_index += 1;
                    if self.key_index == self.keys.len() {
                        let last = self.keys.last().copied();
                        self.keys = self.next_round(last, &mut random);
                        self.key_index = 0;
                    }
                    self.start_scale();
                } else {
                    self.update_card();
                }
            }
        }
    }

    /// The first round starts on the picked key, whatever the order.
    fn first_round(&self, random: impl FnMut() -> f64) -> Vec<usize> {
        let start = self.settings.start;
        match self.settings.order {
            Order::Random => {
                let mut keys = scales::shuffled_keys(None, random);
                let at = keys.iter().position(|&k| k == start).unwrap();
                keys.swap(0, at);
                keys
            }
            _ => self.next_round(None, random),
        }
    }

    fn next_round(&self, last: Option<usize>, random: impl FnMut() -> f64) -> Vec<usize> {
        let start = self.settings.start;
        match self.settings.order {
            Order::Repeat => vec![start],
            Order::Circle => (0..KEY_COUNT).map(|k| (start + k) % KEY_COUNT).collect(),
            Order::Random => scales::shuffled_keys(last, random),
        }
    }

    fn index(&self) -> usize {
        self.keys[self.key_index]
    }

    fn start_scale(&mut self) {
        self.scale = Key::on_circle(self.settings.quality, self.index()).scale();
        self.note_index = 0;
        self.update_card();
    }

    fn update_card(&mut self) {
        let index = self.index();
        self.card = Card {
            note: self.scale[self.note_index],
            scale: Some(ScaleProgress {
                key: Key::on_circle(self.settings.quality, index),
                index,
                step: self.note_index + 1,
                total: self.scale.len(),
            }),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scales(quality: Quality, start: usize, order: Order) -> Settings {
        Settings {
            mode: Mode::Scales,
            quality,
            start,
            order,
        }
    }

    /// Names of the scales started over `cards` cards.
    fn scale_names(
        settings: Settings,
        cards: usize,
        mut random: impl FnMut() -> f64,
    ) -> Vec<String> {
        let mut quiz = Quiz::new(settings, &mut random);
        let mut seen = Vec::new();
        for _ in 0..cards {
            let progress = quiz.card().scale.clone().unwrap();
            if progress.step == 1 {
                seen.push(progress.key.name());
            }
            quiz.advance(&mut random);
        }
        seen
    }

    fn pseudo_random() -> impl FnMut() -> f64 {
        let mut seed = 0.7_f64;
        move || {
            seed = (seed * 9301.0 + 0.49297).fract();
            seed
        }
    }

    #[test]
    fn circle_order_walks_the_circle_and_wraps() {
        let seen = scale_names(scales(Quality::Major, 0, Order::Circle), 15 * 13, || 0.3);
        assert_eq!(&seen[..3], ["C major", "G major", "D major"]);
        assert_eq!(seen[11], "F major");
        assert_eq!(seen[12], "C major");
    }

    #[test]
    fn circle_order_starts_on_the_picked_key() {
        let seen = scale_names(scales(Quality::Minor, 10, Order::Circle), 15 * 4, || 0.3);
        assert_eq!(seen, ["G minor", "D minor", "A minor", "E minor"]);
    }

    #[test]
    fn repeat_stays_on_one_key() {
        let seen = scale_names(scales(Quality::Major, 9, Order::Repeat), 15 * 3, || 0.3);
        assert_eq!(seen, ["E♭ major", "E♭ major", "E♭ major"]);
    }

    #[test]
    fn each_scale_plays_all_its_notes() {
        let mut quiz = Quiz::new(scales(Quality::Major, 0, Order::Circle), || 0.5);
        let mut steps = Vec::new();
        for _ in 0..16 {
            steps.push(quiz.card().scale.clone().unwrap().step);
            quiz.advance(|| 0.5);
        }
        assert_eq!(steps, (1..=15).chain([1]).collect::<Vec<_>>());
    }

    #[test]
    fn random_order_starts_on_the_picked_key_and_covers_every_key() {
        for start in 0..KEY_COUNT {
            let settings = scales(Quality::Minor, start, Order::Random);
            let seen = scale_names(settings, 15 * 24, pseudo_random());
            assert_eq!(seen[0], Key::on_circle(Quality::Minor, start).name());
            for round in seen.chunks(KEY_COUNT) {
                let mut sorted = round.to_vec();
                sorted.sort();
                sorted.dedup();
                assert_eq!(sorted.len(), KEY_COUNT);
            }
            for pair in seen.windows(2) {
                assert_ne!(pair[0], pair[1]);
            }
        }
    }

    #[test]
    fn any_note_mode_has_no_scale() {
        let mut quiz = Quiz::new(Settings::default(), || 0.4);
        for _ in 0..20 {
            assert!(quiz.card().scale.is_none());
            quiz.advance(|| 0.4);
        }
    }
}
