//! Karakter, kamera first person, senter, baterai, dan kualitas grafis.
use avian3d::prelude::*;
use bevy::{
    core_pipeline::tonemapping::Tonemapping, pbr::DistanceFog, pbr::FogFalloff, prelude::*,
};

use crate::{bridge::*, state::*};

pub const SPAWN: Vec3 = Vec3::new(0.0, 0.9, 14.5);

#[derive(Component)]
pub struct Player {
    pub yaw: f32,
    pub pitch: f32,
    distance: f32,
}

#[derive(Component)]
pub struct Eye;

#[derive(Component)]
pub struct Flashlight {
    pub on: bool,
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Player {
            yaw: 0.0,
            pitch: 0.0,
            distance: 0.0,
        },
        Transform::from_translation(SPAWN),
        RigidBody::Dynamic,
        Collider::capsule(0.3, 1.1),
        LockedAxes::ROTATION_LOCKED,
        Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
        TransformInterpolation,
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Tonemapping::ReinhardLuminance,
        DistanceFog {
            color: Color::srgb(0.025, 0.032, 0.042),
            falloff: FogFalloff::Exponential { density: 0.075 },
            ..default()
        },
        Transform::from_translation(SPAWN + Vec3::Y * 0.7),
        Eye,
        children![(
            SpotLight {
                color: Color::srgb(1.0, 0.94, 0.82),
                intensity: 250_000.0,
                range: 18.0,
                inner_angle: 0.2,
                outer_angle: 0.46,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.18, -0.15, 0.0),
            Flashlight { on: false },
        )],
    ));
}

fn walk(
    controls: Res<Controls>,
    settings: Res<Settings>,
    game: Res<Game>,
    time: Res<Time>,
    mut sfx: ResMut<SfxQueue>,
    mut noise: ResMut<Noise>,
    mut player: Single<(&mut Player, &Transform, &mut LinearVelocity)>,
) {
    let (player, body, velocity) = &mut *player;
    if !game.active() {
        velocity.x = 0.0;
        velocity.z = 0.0;
        return;
    }
    player.yaw -= controls.look.x * 0.0032 * settings.sensitivity;
    player.pitch =
        (player.pitch - controls.look.y * 0.0032 * settings.sensitivity).clamp(-1.4, 1.4);

    let speed = if controls.sprint { 4.6 } else { 2.5 };
    let local = Vec3::new(controls.movement.x, 0.0, -controls.movement.y);
    let wish = Quat::from_rotation_y(player.yaw) * local * speed;
    velocity.x = wish.x;
    velocity.z = wish.z;

    let before = player.distance;
    player.distance += wish.length() * time.delta_secs();
    if (before / 1.7) as u32 != (player.distance / 1.7) as u32 {
        sfx.0.push((Sfx::Step, None));
        // Lari terdengar jauh, jalan pelan hampir senyap
        let radius = if controls.sprint {
            11.0
        } else if controls.movement.length() > 0.6 {
            4.0
        } else {
            1.5
        };
        noise.0.push((body.translation, radius));
    }
}

fn camera(
    controls: Res<Controls>,
    settings: Res<Settings>,
    time: Res<Time>,
    player: Single<(&Player, &Transform), Without<Eye>>,
    mut eye: Single<(&mut Transform, &mut Projection), With<Eye>>,
) {
    let (player, body) = *player;
    let moving = controls.movement.length();
    let phase = player.distance * std::f32::consts::TAU / 1.7;
    let bob = phase.sin().abs() * 0.045 * settings.bob * moving;
    let sway = (time.elapsed_secs() * 0.9).sin() * 0.004 * settings.bob;
    let (transform, projection) = &mut *eye;
    transform.translation = body.translation + Vec3::Y * (0.7 + bob);
    transform.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, sway);
    if let Projection::Perspective(lens) = &mut **projection {
        let target: f32 = if controls.sprint && moving > 0.1 {
            1.28
        } else {
            1.18
        };
        lens.fov = lens.fov.lerp(target, (time.delta_secs() * 6.0).min(1.0));
    }
}

fn flashlight(
    controls: Res<Controls>,
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    mut light: Single<(&mut Flashlight, &mut SpotLight)>,
) {
    let (torch, spot) = &mut *light;
    if game.active() && controls.commands.iter().any(|c| c == "flashlight") {
        torch.on = !torch.on;
        sfx.0.push((Sfx::Click, None));
    }
    if torch.on && game.active() {
        game.battery = (game.battery - time.delta_secs() * 0.35).max(0.0);
    }
    let mut power = if torch.on && game.battery > 0.0 {
        250_000.0
    } else {
        0.0
    };
    // Berkedip saat baterai lemah
    if game.battery < 15.0 && (time.elapsed_secs() * 13.0).sin() > 0.7 {
        power *= 0.25;
    }
    spot.intensity = power;
}

fn quality(
    settings: Res<Settings>,
    mut msaa: Single<&mut Msaa, With<Eye>>,
    mut spot: Single<&mut SpotLight, With<Flashlight>>,
) {
    if settings.is_changed() {
        spot.shadow_maps_enabled = settings.quality >= 2;
        **msaa = if settings.quality >= 3 {
            Msaa::Sample4
        } else {
            Msaa::Off
        };
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, (walk, camera, flashlight, quality).chain());
    }
}
