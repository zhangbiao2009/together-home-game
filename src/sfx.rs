//! Little 8-bit sound effects, synthesized from code (no sound files).
//! Pure functions with no macroquad, so they can be tested without a sound card.

use crate::sim::world::Event;

pub const SAMPLE_RATE: u32 = 22050;
const SR: f32 = SAMPLE_RATE as f32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Jump,
    Stomp,
    Squash,
    Death,
    Fruit,
    Key,
    DoorOpen,
    GateOpen,
    GateClose,
    Clear,
}

impl Sfx {
    pub const ALL: [Sfx; 10] = [
        Sfx::Jump,
        Sfx::Stomp,
        Sfx::Squash,
        Sfx::Death,
        Sfx::Fruit,
        Sfx::Key,
        Sfx::DoorOpen,
        Sfx::GateOpen,
        Sfx::GateClose,
        Sfx::Clear,
    ];
}

/// Which sound a simulation event makes.
pub fn sfx_for(event: &Event) -> Option<Sfx> {
    Some(match event {
        Event::Jumped { .. } => Sfx::Jump,
        Event::MushroomStomped { .. } => Sfx::Stomp,
        Event::Squashed { .. } => Sfx::Squash,
        Event::Died { .. } => Sfx::Death,
        Event::FruitTaken { .. } => Sfx::Fruit,
        Event::KeyTaken { .. } => Sfx::Key,
        Event::DoorOpened => Sfx::DoorOpen,
        Event::GateOpened => Sfx::GateOpen,
        Event::GateClosed => Sfx::GateClose,
        Event::LevelComplete => Sfx::Clear,
        Event::CheckpointLit { .. } => Sfx::Key,
    })
}

#[derive(Clone, Copy)]
enum Wave {
    /// Pulse wave with the given duty cycle (0.5 = square).
    Pulse(f32),
    Triangle,
    /// Random levels held for one period of the note's frequency.
    Noise,
}

/// One note whose pitch glides from `f0` to `f1` Hz over `secs`.
#[derive(Clone, Copy)]
struct Note {
    wave: Wave,
    f0: f32,
    f1: f32,
    secs: f32,
}

const fn n(wave: Wave, f0: f32, f1: f32, secs: f32) -> Note {
    Note { wave, f0, f1, secs }
}

const SQ: Wave = Wave::Pulse(0.5);
const THIN: Wave = Wave::Pulse(0.25);

/// Mono samples at `SAMPLE_RATE`, peak between 0.2 and 0.6, fading to silence.
pub fn synth(s: Sfx) -> Vec<f32> {
    let (raw, peak) = match s {
        Sfx::Jump => (seq(&[n(THIN, 280.0, 560.0, 0.13)]), 0.3),
        Sfx::Stomp => (
            mix(&[seq(&[n(Wave::Noise, 3000.0, 800.0, 0.09)]), seq(&[n(SQ, 360.0, 110.0, 0.14)])]),
            0.45,
        ),
        Sfx::Squash => (
            seq(&[n(Wave::Triangle, 150.0, 450.0, 0.07), n(Wave::Triangle, 450.0, 120.0, 0.16)]),
            0.45,
        ),
        Sfx::Death => (
            mix(&[seq(&[n(Wave::Noise, 2500.0, 300.0, 0.35)]), seq(&[n(SQ, 420.0, 90.0, 0.3)])]),
            0.45,
        ),
        Sfx::Fruit => (seq(&[n(SQ, 988.0, 988.0, 0.05), n(SQ, 1319.0, 1319.0, 0.08)]), 0.3),
        Sfx::Key => (
            seq(&[
                n(THIN, 784.0, 784.0, 0.05),
                n(THIN, 988.0, 988.0, 0.05),
                n(THIN, 1175.0, 1175.0, 0.05),
                n(THIN, 1568.0, 1568.0, 0.12),
            ]),
            0.35,
        ),
        Sfx::DoorOpen => (
            seq(&[
                n(Wave::Noise, 1500.0, 500.0, 0.06),
                n(SQ, 392.0, 392.0, 0.1),
                n(SQ, 523.0, 523.0, 0.16),
            ]),
            0.4,
        ),
        Sfx::GateOpen => (
            mix(&[seq(&[n(SQ, 110.0, 220.0, 0.25)]), seq(&[n(Wave::Noise, 900.0, 900.0, 0.25)])]),
            0.4,
        ),
        Sfx::GateClose => (
            mix(&[seq(&[n(SQ, 220.0, 70.0, 0.16)]), seq(&[n(Wave::Noise, 600.0, 200.0, 0.12)])]),
            0.45,
        ),
        Sfx::Clear => (
            seq(&[
                n(SQ, 523.0, 523.0, 0.09),
                n(SQ, 659.0, 659.0, 0.09),
                n(SQ, 784.0, 784.0, 0.09),
                n(SQ, 1047.0, 1047.0, 0.33),
            ]),
            0.45,
        ),
    };
    finish(raw, peak)
}

/// Notes one after another.
fn seq(notes: &[Note]) -> Vec<f32> {
    let mut seed = 0x2545_F491u32;
    notes.iter().flat_map(|note| render(note, &mut seed)).collect()
}

/// Parts played on top of each other.
fn mix(parts: &[Vec<f32>]) -> Vec<f32> {
    let len = parts.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![0.0; len];
    for part in parts {
        for (o, s) in out.iter_mut().zip(part) {
            *o += s;
        }
    }
    out
}

fn render(note: &Note, seed: &mut u32) -> Vec<f32> {
    let len = (note.secs * SR) as usize;
    let attack = 0.004 * SR;
    let mut phase = 0.0f32;
    let mut held = 0.0f32;
    (0..len)
        .map(|i| {
            let t = i as f32 / len as f32;
            let f = note.f0 * (note.f1 / note.f0).powf(t);
            let next = phase + f / SR;
            let wrapped = next >= 1.0;
            phase = next.fract();
            let v = match note.wave {
                Wave::Pulse(duty) => {
                    if phase < duty {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Wave::Noise => {
                    if wrapped || i == 0 {
                        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        held = (*seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
                    }
                    held
                }
            };
            let env = (i as f32 / attack).min(1.0) * (1.0 - t);
            v * env
        })
        .collect()
}

/// Scales to the wanted peak and fades the last few milliseconds to silence.
fn finish(mut x: Vec<f32>, peak: f32) -> Vec<f32> {
    let max = x.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if max > 0.0 {
        let k = peak / max;
        x.iter_mut().for_each(|s| *s *= k);
    }
    let fade = 128.min(x.len());
    let start = x.len() - fade;
    for (j, s) in x[start..].iter_mut().enumerate() {
        *s *= 1.0 - (j + 1) as f32 / fade as f32;
    }
    x
}

/// A 16-bit mono PCM WAV file at `SAMPLE_RATE`.
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVE");
    b.extend_from_slice(b"fmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    b.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    b
}
