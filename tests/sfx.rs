use together_home::sfx::{sfx_for, synth, wav_bytes, Sfx, SAMPLE_RATE};
use together_home::sim::world::Event;

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

#[test]
fn every_sound_is_short_and_moderately_loud() {
    for s in Sfx::ALL {
        let x = synth(s);
        let secs = x.len() as f32 / SAMPLE_RATE as f32;
        assert!((0.05..=0.8).contains(&secs), "{s:?} lasts {secs} s");
        let p = peak(&x);
        assert!((0.2..=0.6).contains(&p), "{s:?} peak {p}");
    }
}

#[test]
fn every_sound_ends_quietly() {
    for s in Sfx::ALL {
        let x = synth(s);
        let tail = peak(&x[x.len() - 20..]);
        assert!(tail < 0.02, "{s:?} ends with a click: {tail}");
    }
}

#[test]
fn sounds_are_all_different() {
    for (i, a) in Sfx::ALL.iter().enumerate() {
        for b in &Sfx::ALL[i + 1..] {
            assert_ne!(synth(*a), synth(*b), "{a:?} and {b:?} are identical");
        }
    }
}

#[test]
fn synthesis_is_deterministic() {
    for s in Sfx::ALL {
        assert_eq!(wav_bytes(&synth(s)), wav_bytes(&synth(s)), "{s:?}");
    }
}

#[test]
fn wav_header_is_pcm_mono_22050_hz_16_bit() {
    let samples = vec![0.0, 0.5, -0.5, 1.0];
    let b = wav_bytes(&samples);
    assert_eq!(&b[0..4], b"RIFF");
    assert_eq!(u32_at(&b, 4) as usize, b.len() - 8);
    assert_eq!(&b[8..12], b"WAVE");
    assert_eq!(&b[12..16], b"fmt ");
    assert_eq!(u32_at(&b, 16), 16);
    assert_eq!(u16_at(&b, 20), 1, "PCM");
    assert_eq!(u16_at(&b, 22), 1, "mono");
    assert_eq!(u32_at(&b, 24), 22050);
    assert_eq!(u32_at(&b, 28), 44100, "byte rate");
    assert_eq!(u16_at(&b, 32), 2, "block align");
    assert_eq!(u16_at(&b, 34), 16, "bits");
    assert_eq!(&b[36..40], b"data");
    assert_eq!(u32_at(&b, 40), 8);
    assert_eq!(b.len(), 44 + 8);
    let s: Vec<i16> = b[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
    assert_eq!(s, vec![0, 16383, -16383, 32767]);
}

#[test]
fn events_map_to_sounds() {
    let cases = [
        (Event::Jumped { player: 1 }, Sfx::Jump),
        (Event::MushroomStomped { x: 0.0, y: 0.0 }, Sfx::Stomp),
        (Event::Squashed { player: 0 }, Sfx::Squash),
        (Event::Died { player: 0, x: 0.0, y: 0.0 }, Sfx::Death),
        (Event::FruitTaken { player: 0, x: 0.0, y: 0.0 }, Sfx::Fruit),
        (Event::KeyTaken { player: 1 }, Sfx::Key),
        (Event::DoorOpened, Sfx::DoorOpen),
        (Event::GateOpened, Sfx::GateOpen),
        (Event::GateClosed, Sfx::GateClose),
        (Event::LevelComplete, Sfx::Clear),
        (Event::CheckpointLit { x: 0.0, y: 0.0 }, Sfx::Key),
    ];
    for (e, want) in cases {
        assert_eq!(sfx_for(&e), Some(want), "{e:?}");
    }
}
