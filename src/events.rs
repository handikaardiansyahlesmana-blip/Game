//! Event director: tiap kejadian sekali saja, dengan jeda agar tegangan bertahap.
use bevy::prelude::*;

use crate::{bridge::emit, level::*, player::Player, state::*};

#[derive(Default)]
struct Director {
    done: u32,
    cooldown: f32,
    blackout: f32,
    shadow: f32,
}

#[allow(clippy::too_many_arguments)]
fn direct(
    time: Res<Time>,
    game: Res<Game>,
    mut sfx: ResMut<SfxQueue>,
    mut state: Local<Director>,
    player: Single<&Transform, With<Player>>,
    mut lamps: Query<(&Lamp, &mut PointLight)>,
    mut shadow: Single<(&mut Transform, &mut Visibility), (With<Shadow>, Without<Player>)>,
    mut chair: Query<&mut Transform, (With<Chair>, Without<Player>, Without<Shadow>)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    state.blackout = (state.blackout - dt).max(0.0);

    for (lamp, mut light) in &mut lamps {
        let flicker = if (t * 7.3 + lamp.phase).sin() * (t * 2.9 + lamp.phase * 3.0).sin() > 0.82 {
            0.15
        } else {
            1.0
        };
        let power = if game.has(LISTRIK) { 1.0 } else { 0.45 };
        light.intensity = if state.blackout > 0.0 {
            0.0
        } else {
            lamp.base * flicker * power
        };
    }

    let (figure, visible) = &mut *shadow;
    if state.shadow > 0.0 {
        state.shadow -= dt;
        // Hilang jika waktunya habis atau didekati
        if state.shadow <= 0.0 || figure.translation.distance(player.translation) < 4.0 {
            state.shadow = 0.0;
            **visible = Visibility::Hidden;
        }
    }

    if !game.active() {
        return;
    }
    state.cooldown -= dt;
    if state.cooldown > 0.0 {
        return;
    }

    let p = player.translation;
    let inside = p.z < 5.0;
    let behind = p - *player.forward() * 3.0;
    let events = [
        inside,
        inside && game.has(KUNCI),
        game.has(PINTU_KANTOR) && p.x < -7.0,
        game.has(SEKERING) && p.x < 5.0,
        game.has(RADIO) && inside,
        game.has(PINTU_UTARA) && p.z < -7.0,
    ];
    let Some(next) = (0..events.len()).find(|i| events[*i] && state.done & (1 << i) == 0) else {
        return;
    };
    state.done |= 1 << next;
    state.cooldown = 14.0;
    match next {
        0 => {
            state.blackout = 2.2;
            sfx.0.push((Sfx::Creak, Some(Vec3::new(0.0, 2.0, 6.0))));
        }
        1 => {
            sfx.0.push((Sfx::Step, Some(behind)));
            sfx.0.push((Sfx::Knock, Some(Vec3::new(-6.0, 1.5, 0.0))));
            emit("subtitle", "Ada langkah kaki di belakangmu.");
        }
        2 => {
            sfx.0.push((Sfx::Static, Some(Vec3::new(-10.0, 1.0, -0.3))));
            emit("subtitle", "Radio itu menyala sendiri.");
        }
        3 => {
            // Kursi tunggu bergeser saat pemain kembali
            for mut chair in &mut chair {
                chair.translation += Vec3::new(-2.4, 0.0, -0.8);
            }
            figure.translation = Vec3::new(0.0, 1.0, 9.5);
            **visible = Visibility::Visible;
            state.shadow = 5.0;
            sfx.0.push((Sfx::Knock, Some(Vec3::new(0.0, 1.5, 6.0))));
        }
        4 => {
            sfx.0.push((Sfx::Whisper, Some(behind)));
            emit("subtitle", "\"...Raka.\"");
        }
        _ => {
            figure.translation = Vec3::new(0.0, 1.0, -15.2);
            **visible = Visibility::Visible;
            state.shadow = 4.0;
            state.blackout = 0.8;
        }
    }
}

fn dust(time: Res<Time>, mut specks: Query<(&Dust, &mut Transform)>) {
    let t = time.elapsed_secs() * 0.15;
    for (dust, mut transform) in &mut specks {
        let p = dust.0;
        transform.translation =
            p + Vec3::new((t + p.z).sin(), (t * 1.3 + p.x).sin(), (t + p.y).cos()) * 0.25;
    }
}

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (direct, dust));
    }
}
