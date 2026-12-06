//! Plays the synthesized sound effects. The sounds load in the background,
//! so the game starts, and stays playable, even if audio never gets ready
//! (no sound device, or a browser still waiting for the first key press).

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::experimental::coroutines::{start_coroutine, Coroutine};
use together_home::sfx::{sfx_for, synth, wav_bytes, Sfx};
use together_home::sim::world::Event;

pub struct Audio {
    loading: Option<Coroutine<Vec<(Sfx, Sound)>>>,
    sounds: Vec<(Sfx, Sound)>,
    /// Sounds to play at the end of this frame, each at most once.
    pending: Vec<Sfx>,
    pub muted: bool,
}

impl Audio {
    pub fn start() -> Audio {
        let loading = start_coroutine(async move {
            let mut sounds = Vec::new();
            for s in Sfx::ALL {
                if let Ok(sound) = load_sound_from_bytes(&wav_bytes(&synth(s))).await {
                    sounds.push((s, sound));
                }
            }
            sounds
        });
        Audio { loading: Some(loading), sounds: Vec::new(), pending: Vec::new(), muted: false }
    }

    /// Remembers the sounds for one simulation step's events.
    pub fn queue(&mut self, events: &[Event]) {
        for s in events.iter().filter_map(sfx_for) {
            if !self.pending.contains(&s) {
                self.pending.push(s);
            }
        }
    }

    /// Plays what this frame queued.
    pub fn flush(&mut self) {
        if let Some(sounds) = self.loading.as_ref().and_then(|c| c.retrieve()) {
            self.sounds = sounds;
            self.loading = None;
        }
        if !self.muted {
            for s in &self.pending {
                if let Some((_, sound)) = self.sounds.iter().find(|(k, _)| k == s) {
                    play_sound(sound, PlaySoundParams { looped: false, volume: 1.0 });
                }
            }
        }
        self.pending.clear();
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }
}
