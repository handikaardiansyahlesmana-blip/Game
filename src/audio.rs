//! Semua suara disintesis lewat kode. Arah dan jarak dihitung manual.
use std::collections::VecDeque;

use bevy::prelude::*;
use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Panning, Tween,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

use crate::{bridge::Controls, player::Eye, state::*};

const RATE: u32 = 22_050;

#[derive(Default)]
struct Engine {
    manager: Option<AudioManager<DefaultBackend>>,
    sounds: Vec<(Sfx, StaticSoundData)>,
    handles: VecDeque<kira::sound::static_sound::StaticSoundHandle>,
    ambient: Option<kira::sound::static_sound::StaticSoundHandle>,
}

fn synth(seconds: f32, mut wave: impl FnMut(f32, f32) -> f32) -> StaticSoundData {
    let count = (seconds * RATE as f32) as u32;
    let mut seed = 0x2545_f491_u32;
    let frames: Vec<Frame> = (0..count)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let white = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
            Frame::from_mono(wave(i as f32 / RATE as f32, white).clamp(-1.0, 1.0))
        })
        .collect();
    StaticSoundData {
        sample_rate: RATE,
        frames: frames.into(),
        settings: StaticSoundSettings::default(),
        slice: None,
    }
}

fn library() -> Vec<(Sfx, StaticSoundData)> {
    use std::f32::consts::TAU;
    let mut low = 0.0_f32;
    let step = synth(0.18, move |t, n| {
        low += (n - low) * 0.12;
        low * (-t * 28.0).exp() * 1.4
    });
    let creak = synth(1.1, |t, n| {
        let f = 180.0 + 90.0 * (t * 5.0).sin();
        ((t * f).fract() - 0.5) * 0.25 * (t * 2.8).sin().abs() + n * 0.01
    });
    let click = synth(0.05, |t, n| n * (-t * 130.0).exp() * 0.5);
    let noise = synth(1.4, |t, n| n * 0.18 * (0.6 + 0.4 * (t * 37.0).sin()));
    let mut band = 0.0_f32;
    let whisper = synth(1.8, move |t, n| {
        band += (n - band) * 0.3;
        band * 0.45 * (t * 4.4).sin().abs() * (1.0 - t / 1.8) + (t * TAU * 210.0).sin() * 0.02
    });
    let knock = synth(0.9, |t, _| {
        let hit = t % 0.3;
        (hit * TAU * 90.0).sin() * (-hit * 30.0).exp() * 0.8
    });
    let growl = synth(1.2, |t, n| {
        let throat = ((t * 62.0).fract() - 0.5) * (0.6 + 0.4 * (t * 23.0).sin());
        (throat * 0.7 + n * 0.08) * (t * TAU / 2.4).sin()
    });
    let heart = synth(0.4, |t, _| {
        let second = (t - 0.18).max(0.0);
        let first = (t * TAU * 55.0).sin() * (-t * 25.0).exp();
        let after = (second * TAU * 48.0).sin() * (-second * 25.0).exp();
        (first + after * 0.7) * 0.7
    });
    vec![
        (Sfx::Growl, growl),
        (Sfx::Heart, heart),
        (Sfx::Step, step),
        (Sfx::Creak, creak),
        (Sfx::Click, click),
        (Sfx::Static, noise),
        (Sfx::Whisper, whisper),
        (Sfx::Knock, knock),
    ]
}

/// Dengung listrik 50 Hz dan angin, panjang 4 detik agar menyambung mulus.
fn drone() -> StaticSoundData {
    use std::f32::consts::TAU;
    let mut wind = 0.0_f32;
    synth(4.0, move |t, n| {
        wind += (n - wind) * 0.02;
        (t * TAU * 50.0).sin() * 0.025 + wind * 0.35 * (0.6 + 0.4 * (t * TAU / 4.0).sin())
    })
    .loop_region(..)
}

fn play(
    mut engine: NonSendMut<Engine>,
    mut queue: ResMut<SfxQueue>,
    controls: Res<Controls>,
    settings: Res<Settings>,
    game: Res<Game>,
    eye: Single<&Transform, With<Eye>>,
) {
    let engine = &mut *engine;
    // AudioContext baru boleh dibuat setelah pemain menekan tombol
    if engine.manager.is_none() && controls.commands.iter().any(|c| c == "start") {
        if let Ok(mut manager) =
            AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
        {
            engine.sounds = library();
            engine.ambient = manager.play(drone()).ok();
            engine.manager = Some(manager);
        }
    }
    let master = settings.volume.max(0.001);
    if let Some(ambient) = &mut engine.ambient {
        let level = if game.paused { 0.001 } else { master * 0.7 };
        ambient.set_volume(Decibels(20.0 * level.log10()), Tween::default());
    }
    let requests = std::mem::take(&mut queue.0);
    let Some(manager) = &mut engine.manager else {
        return;
    };
    for (sfx, position) in requests {
        let Some((_, data)) = engine.sounds.iter().find(|(s, _)| *s == sfx) else {
            continue;
        };
        let (mut gain, mut pan) = (master, 0.0);
        if let Some(position) = position {
            let offset = position - eye.translation;
            let distance = offset.length();
            let direction = offset.normalize_or_zero();
            pan = direction.dot(*eye.right()) * 0.85;
            gain *= 1.0 / (1.0 + distance * 0.18);
            // Suara dari belakang dibuat lebih redup
            if direction.dot(*eye.forward()) < 0.0 {
                gain *= 0.7;
            }
        }
        if let Ok(mut handle) = manager.play(data.clone()) {
            handle.set_volume(Decibels(20.0 * gain.max(0.001).log10()), Tween::default());
            handle.set_panning(Panning(pan), Tween::default());
            engine.handles.push_back(handle);
            if engine.handles.len() > 12 {
                engine.handles.pop_front();
            }
        }
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_non_send(Engine::default())
            .add_systems(PostUpdate, play);
    }
}
