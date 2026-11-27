//! Major and natural minor scales around the circle of fifths.
//!
//! Each scale is spelled with one letter per degree, so F♯ major has an E♯
//! and D♯ minor has an E♯ too; the notes carry their own accidentals (there
//! is no key signature). Every scale starts on the tonic between C4 and B4
//! and runs up an octave and back down, which keeps it inside the fingering
//! chart (the highest note used is B5).

use crate::notes::{Accidental, Note};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Major,
    Minor,
}

impl Quality {
    /// Semitones from each degree to the next, tonic to octave.
    fn steps(self) -> [u8; 7] {
        match self {
            Quality::Major => [2, 2, 1, 2, 2, 2, 1],
            Quality::Minor => [2, 1, 2, 2, 1, 2, 2],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Quality::Major => "major",
            Quality::Minor => "minor",
        }
    }
}

/// A key as a tonic letter and accidental.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub letter: char,
    pub accidental: Accidental,
    pub quality: Quality,
}

use Accidental::{Flat as F, Natural as N, Sharp as S};

/// Major keys clockwise round the circle of fifths, starting from C.
const MAJOR_TONICS: [(char, Accidental); 12] = [
    ('C', N),
    ('G', N),
    ('D', N),
    ('A', N),
    ('E', N),
    ('B', N),
    ('F', S),
    ('D', F),
    ('A', F),
    ('E', F),
    ('B', F),
    ('F', N),
];

/// The relative minors of [`MAJOR_TONICS`], in the same order.
const MINOR_TONICS: [(char, Accidental); 12] = [
    ('A', N),
    ('E', N),
    ('B', N),
    ('F', S),
    ('C', S),
    ('G', S),
    ('D', S),
    ('B', F),
    ('F', N),
    ('C', N),
    ('G', N),
    ('D', N),
];

/// Number of keys on the circle.
pub const KEY_COUNT: usize = 12;

const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];

/// Pitch class of a natural letter (C = 0).
fn letter_pitch_class(letter: char) -> i32 {
    match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        _ => 11,
    }
}

fn accidental_offset(accidental: Accidental) -> i32 {
    match accidental {
        Accidental::Natural => 0,
        Accidental::Sharp => 1,
        Accidental::Flat => -1,
    }
}

/// Spell `midi` with `letter`, which must be at most a semitone away.
fn spell_with_letter(midi: u8, letter: char) -> Note {
    let diff = (i32::from(midi) - letter_pitch_class(letter)).rem_euclid(12);
    let accidental = match diff {
        0 => Accidental::Natural,
        1 => Accidental::Sharp,
        11 => Accidental::Flat,
        _ => panic!("{midi} cannot be spelled as a {letter}"),
    };
    Note {
        midi,
        letter,
        accidental,
    }
}

impl Key {
    /// The key at `index` (0..12) clockwise round the circle from C major or
    /// A minor.
    pub fn on_circle(quality: Quality, index: usize) -> Self {
        let (letter, accidental) = match quality {
            Quality::Major => MAJOR_TONICS[index],
            Quality::Minor => MINOR_TONICS[index],
        };
        Key {
            letter,
            accidental,
            quality,
        }
    }

    /// Name for display, e.g. "F♯ major".
    pub fn name(&self) -> String {
        format!("{} {}", self.tonic_name(), self.quality.label())
    }

    /// Short name for the wheel: "F♯" for a major key, "F♯m" for a minor one.
    pub fn short_name(&self) -> String {
        match self.quality {
            Quality::Major => self.tonic_name(),
            Quality::Minor => format!("{}m", self.tonic_name()),
        }
    }

    fn tonic_name(&self) -> String {
        Note {
            midi: 0,
            letter: self.letter,
            accidental: self.accidental,
        }
        .name()
    }

    /// The scale an octave up from the tonic and back down: 15 notes, the
    /// top one played once.
    pub fn scale(&self) -> Vec<Note> {
        let tonic_pc =
            (letter_pitch_class(self.letter) + accidental_offset(self.accidental)).rem_euclid(12);
        let mut midi = 60 + tonic_pc as u8;
        let first_letter = LETTERS.iter().position(|&l| l == self.letter).unwrap();

        let mut up = Vec::with_capacity(8);
        up.push(spell_with_letter(midi, self.letter));
        for (degree, step) in self.quality.steps().into_iter().enumerate() {
            midi += step;
            up.push(spell_with_letter(
                midi,
                LETTERS[(first_letter + degree + 1) % 7],
            ));
        }

        let down = up.iter().rev().skip(1).copied().collect::<Vec<_>>();
        up.extend(down);
        up
    }
}

/// The key signature of the keys at `index` round the circle, e.g. "2♯" or
/// "3♭" ("" for C major and A minor).
pub fn key_signature(index: usize) -> String {
    match index {
        0 => String::new(),
        1..=6 => format!("{index}♯"),
        _ => format!("{}♭", KEY_COUNT - index),
    }
}

/// The sharps or flats of a key signature, in the order they are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signature {
    pub accidental: Accidental,
    pub count: usize,
}

/// Sharps in signature order (F C G D A E B) with their treble-staff
/// positions (half staff-spaces above the bottom line, as
/// [`Note::staff_position`]).
const SHARP_ORDER: [(char, i32); 7] = [
    ('F', 8),
    ('C', 5),
    ('G', 9),
    ('D', 6),
    ('A', 3),
    ('E', 7),
    ('B', 4),
];

/// Flats in signature order (B E A D G C F) with their staff positions.
const FLAT_ORDER: [(char, i32); 7] = [
    ('B', 4),
    ('E', 7),
    ('A', 3),
    ('D', 6),
    ('G', 2),
    ('C', 5),
    ('F', 1),
];

impl Signature {
    /// The signature of the keys at `index` round the circle.
    pub fn on_circle(index: usize) -> Self {
        match index {
            0..=6 => Signature {
                accidental: Accidental::Sharp,
                count: index,
            },
            _ => Signature {
                accidental: Accidental::Flat,
                count: KEY_COUNT - index,
            },
        }
    }

    /// Letters and staff positions of the accidentals, in writing order.
    pub fn accidentals(&self) -> &'static [(char, i32)] {
        match self.accidental {
            Accidental::Flat => &FLAT_ORDER[..self.count],
            _ => &SHARP_ORDER[..self.count],
        }
    }

    /// Whether the signature already gives `note` its accidental, so it need
    /// not be written next to the note.
    pub fn covers(&self, note: &Note) -> bool {
        note.accidental == self.accidental
            && self.accidentals().iter().any(|&(l, _)| l == note.letter)
    }
}

/// Circle-of-fifths indices in a random order, from random numbers in
/// `[0, 1)`. The first one is never `avoid_first`, so a new round does not
/// repeat the scale that ended the last one.
pub fn shuffled_keys(avoid_first: Option<usize>, mut random: impl FnMut() -> f64) -> Vec<usize> {
    let mut keys: Vec<usize> = (0..KEY_COUNT).collect();
    // Fisher–Yates.
    for i in (1..KEY_COUNT).rev() {
        let j = ((random() * (i + 1) as f64) as usize).min(i);
        keys.swap(i, j);
    }
    if avoid_first == Some(keys[0]) {
        keys.swap(0, KEY_COUNT - 1);
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{HIGHEST, LOWEST};

    fn names(key: Key) -> Vec<String> {
        key.scale().iter().take(8).map(Note::name).collect()
    }

    #[test]
    fn spells_major_scales() {
        let major = |i| names(Key::on_circle(Quality::Major, i));
        assert_eq!(major(0), ["C", "D", "E", "F", "G", "A", "B", "C"]);
        assert_eq!(major(1), ["G", "A", "B", "C", "D", "E", "F♯", "G"]);
        assert_eq!(major(6), ["F♯", "G♯", "A♯", "B", "C♯", "D♯", "E♯", "F♯"]);
        assert_eq!(major(7), ["D♭", "E♭", "F", "G♭", "A♭", "B♭", "C", "D♭"]);
        assert_eq!(major(11), ["F", "G", "A", "B♭", "C", "D", "E", "F"]);
    }

    #[test]
    fn spells_minor_scales() {
        let minor = |i| names(Key::on_circle(Quality::Minor, i));
        assert_eq!(minor(0), ["A", "B", "C", "D", "E", "F", "G", "A"]);
        assert_eq!(minor(6), ["D♯", "E♯", "F♯", "G♯", "A♯", "B", "C♯", "D♯"]);
        assert_eq!(minor(7), ["B♭", "C", "D♭", "E♭", "F", "G♭", "A♭", "B♭"]);
        assert_eq!(minor(11), ["D", "E", "F", "G", "A", "B♭", "C", "D"]);
    }

    #[test]
    fn relative_minors_share_accidentals() {
        for i in 0..KEY_COUNT {
            let count = |q| {
                Key::on_circle(q, i).scale()[..7]
                    .iter()
                    .filter(|n| n.accidental != Accidental::Natural)
                    .count()
            };
            assert_eq!(count(Quality::Major), count(Quality::Minor), "key {i}");
        }
    }

    #[test]
    fn scales_go_up_and_down_within_the_chart() {
        for quality in [Quality::Major, Quality::Minor] {
            for i in 0..KEY_COUNT {
                let scale = Key::on_circle(quality, i).scale();
                assert_eq!(scale.len(), 15);
                assert_eq!(scale[0], scale[14]);
                assert_eq!(scale[7].midi, scale[0].midi + 12);
                assert!((60..72).contains(&scale[0].midi));
                for note in &scale {
                    assert!((LOWEST..=HIGHEST).contains(&note.midi));
                }
                for pair in scale[..8].windows(2) {
                    assert!(pair[0].staff_position() + 1 == pair[1].staff_position());
                }
            }
        }
    }

    #[test]
    fn signatures_cover_every_accidental_in_their_scales() {
        for quality in [Quality::Major, Quality::Minor] {
            for i in 0..KEY_COUNT {
                let signature = Signature::on_circle(i);
                for note in Key::on_circle(quality, i).scale() {
                    if note.accidental != Accidental::Natural {
                        assert!(signature.covers(&note), "{quality:?} {i}: {}", note.name());
                    }
                }
                // Every accidental in the signature is used by the scale.
                for &(letter, _) in signature.accidentals() {
                    assert!(Key::on_circle(quality, i)
                        .scale()
                        .iter()
                        .any(|n| n.letter == letter && n.accidental == signature.accidental));
                }
            }
        }
        assert_eq!(Signature::on_circle(0).accidentals(), &[]);
        assert_eq!(Signature::on_circle(2).accidentals(), &[('F', 8), ('C', 5)]);
        assert_eq!(
            Signature::on_circle(9).accidentals(),
            &[('B', 4), ('E', 7), ('A', 3)]
        );
    }

    #[test]
    fn key_names() {
        assert_eq!(Key::on_circle(Quality::Major, 6).name(), "F♯ major");
        assert_eq!(Key::on_circle(Quality::Minor, 7).name(), "B♭ minor");
        assert_eq!(Key::on_circle(Quality::Minor, 3).short_name(), "F♯m");
        assert_eq!(Key::on_circle(Quality::Major, 7).short_name(), "D♭");
        assert_eq!(key_signature(0), "");
        assert_eq!(key_signature(6), "6♯");
        assert_eq!(key_signature(7), "5♭");
        assert_eq!(key_signature(11), "1♭");
    }

    #[test]
    fn shuffle_is_a_permutation_avoiding_the_last_key() {
        let mut seed = 0.123_f64;
        let mut random = move || {
            seed = (seed * 9301.0 + 0.49297).fract();
            seed
        };
        for avoid in 0..KEY_COUNT {
            let keys = shuffled_keys(Some(avoid), &mut random);
            let mut sorted = keys.clone();
            sorted.sort();
            assert_eq!(sorted, (0..KEY_COUNT).collect::<Vec<_>>());
            assert_ne!(keys[0], avoid);
        }
        // Worst case: every random number pushes `avoid` to the front.
        assert_ne!(shuffled_keys(Some(0), || 0.0)[0], 0);
    }
}
