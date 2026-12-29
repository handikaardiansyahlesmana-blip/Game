//! THE LISTENER: mesin keadaan, pendengaran, penglihatan, dan animasi.
//!
//! Aturan untuk pemain: berdiri diam tidak bersuara, berjalan pelan hampir
//! tak terdengar, berlari terdengar jauh. Senter membuatmu mudah terlihat.
use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{bridge::emit, nav, player::*, state::*};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Idle,
    Patrol,
    Investigate,
    Search,
    Chase,
    Attack,
    Retreat,
}

#[derive(Component)]
pub struct Listener {
    mode: Mode,
    timer: f32,
    target: Vec3,
    lost: f32,
    chased: f32,
    seed: u32,
    step: f32,
    stuck: f32,
    previous: Vec3,
}

#[derive(Component)]
struct Body;

#[derive(Component)]
struct Limb(f32);

#[derive(Resource)]
struct Look {
    skin: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    torso: Handle<Mesh>,
    head: Handle<Mesh>,
    arm: Handle<Mesh>,
    leg: Handle<Mesh>,
    dot: Handle<Mesh>,
    rib: Handle<Mesh>,
    finger: Handle<Mesh>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Look {
        skin: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.3, 0.27),
            perceptual_roughness: 0.55,
            ..default()
        }),
        eye: materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(2.5, 2.2, 1.6),
            ..default()
        }),
        torso: meshes.add(Capsule3d::new(0.2, 0.6)),
        head: meshes.add(Sphere::new(0.15)),
        arm: meshes.add(Capsule3d::new(0.055, 1.15)),
        leg: meshes.add(Capsule3d::new(0.075, 0.8)),
        dot: meshes.add(Sphere::new(0.018)),
        rib: meshes.add(Cuboid::new(0.46, 0.035, 0.1)),
        finger: meshes.add(Capsule3d::new(0.012, 0.3)),
    });
}

fn spawn(commands: &mut Commands, look: &Look) {
    let part = |mesh: &Handle<Mesh>, at: Vec3| {
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(look.skin.clone()),
            Transform::from_translation(at),
        )
    };
    let dot = |x: f32| {
        (
            Mesh3d(look.dot.clone()),
            MeshMaterial3d(look.eye.clone()),
            Transform::from_xyz(x, 0.93, -0.3),
        )
    };
    let (x, z) = nav::NODES[4];
    let start = Vec3::new(x, 1.0, z);
    commands.spawn((
        Listener {
            mode: Mode::Idle,
            timer: 6.0,
            target: start,
            lost: 0.0,
            chased: 0.0,
            seed: 0x9e37_79b9,
            step: 0.0,
            stuck: 0.0,
            previous: start,
        },
        Transform::from_translation(start),
        Visibility::default(),
        RigidBody::Dynamic,
        Collider::capsule(0.3, 1.3),
        LockedAxes::ROTATION_LOCKED,
        Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
        TransformInterpolation,
        children![(
            Body,
            Transform::default(),
            Visibility::default(),
            children![
                (
                    part(&look.torso, Vec3::new(0.0, 0.3, 0.0)),
                    // Tulang rusuk menonjol
                    children![
                        part(&look.rib, Vec3::new(0.0, 0.18, -0.15)),
                        part(&look.rib, Vec3::new(0.0, 0.06, -0.16)),
                        part(&look.rib, Vec3::new(0.0, -0.06, -0.15)),
                    ],
                ),
                // Kepala kecil, miring ke depan
                part(&look.head, Vec3::new(0.06, 0.9, -0.16)),
                (
                    part(&look.arm, Vec3::new(-0.3, -0.05, 0.0)),
                    Limb(0.0),
                    // Jari panjang
                    children![
                        part(&look.finger, Vec3::new(-0.04, -0.75, -0.02)),
                        part(&look.finger, Vec3::new(0.0, -0.78, -0.03)),
                        part(&look.finger, Vec3::new(0.04, -0.74, -0.02)),
                    ],
                ),
                (
                    part(&look.arm, Vec3::new(0.3, -0.05, 0.0)),
                    Limb(3.1),
                    // Jari panjang
                    children![
                        part(&look.finger, Vec3::new(-0.04, -0.75, -0.02)),
                        part(&look.finger, Vec3::new(0.0, -0.78, -0.03)),
                        part(&look.finger, Vec3::new(0.04, -0.74, -0.02)),
                    ],
                ),
                (part(&look.leg, Vec3::new(-0.12, -0.52, 0.0)), Limb(3.1)),
                (part(&look.leg, Vec3::new(0.12, -0.52, 0.0)), Limb(0.0)),
                dot(0.02),
                dot(0.11),
            ],
        )],
    ));
}

fn random(seed: &mut u32, below: usize) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as usize % below
}

fn opened(game: &Game) -> impl Fn(nav::Gate) -> bool + '_ {
    |gate| match gate {
        nav::Gate::Open => true,
        nav::Gate::Office => game.has(PINTU_KANTOR),
        nav::Gate::Storage => game.has(PINTU_GUDANG),
        nav::Gate::North => game.has(PINTU_UTARA),
    }
}

/// Titik berikutnya menuju `target`, mengikuti graf jika terhalang.
fn waypoint(from: Vec3, target: Vec3, game: &Game) -> Vec3 {
    let start = nav::nearest(from.x, from.z);
    let goal = nav::nearest(target.x, target.z);
    if start == goal {
        return target;
    }
    let Some(route) = nav::path(start, goal, opened(game)) else {
        return from;
    };
    let at = |i: usize| Vec3::new(nav::NODES[i].0, from.y, nav::NODES[i].1);
    // Datangi dulu titik terdekat agar tidak memotong sudut dinding
    if from.distance(at(start)) > 0.7 && from.distance(at(route[0])) > from.distance(at(start)) {
        at(start)
    } else {
        at(route[0])
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn think(
    time: Res<Time>,
    mut game: ResMut<Game>,
    look: Res<Look>,
    spatial: SpatialQuery,
    mut noise: ResMut<Noise>,
    mut sfx: ResMut<SfxQueue>,
    torch: Single<&Flashlight>,
    mut player: Single<(Entity, &Transform, &mut Player), Without<Listener>>,
    mut monster: Query<(Entity, &mut Listener, &Transform, &mut LinearVelocity), Without<Player>>,
    mut body: Query<&mut Transform, (With<Body>, Without<Listener>, Without<Player>)>,
    mut commands: Commands,
    mut away: Local<f32>,
    mut danger: Local<i32>,
) {
    let heard = std::mem::take(&mut noise.0);
    let dt = time.delta_secs();
    let present = game.playing && game.has(LISTRIK) && !game.has(TAMAT);

    let Ok((entity, mut it, transform, mut velocity)) = monster.single_mut() else {
        if present && game.active() {
            *away -= dt;
            if *away <= 0.0 {
                spawn(&mut commands, &look);
                emit(
                    "subtitle",
                    "Ada yang bernapas di arah kantor. Jangan bersuara.",
                );
                sfx.0.push((Sfx::Growl, Some(Vec3::new(-8.0, 1.5, 0.0))));
            }
        }
        return;
    };
    if !present {
        commands.entity(entity).despawn();
        return;
    }
    if !game.active() {
        velocity.0 = Vec3::ZERO;
        return;
    }

    let me = transform.translation;
    let target = player.1.translation;
    let offset = target - me;
    let distance = offset.length();

    // Penglihatan: jarak, sudut pandang, lalu raycast
    let range = if torch.on && game.battery > 0.0 {
        11.0
    } else {
        6.0
    };
    let facing = body
        .single()
        .map_or(Vec3::NEG_Z, |b| b.rotation * Vec3::NEG_Z);
    let in_view =
        it.mode == Mode::Chase || distance < 1.8 || facing.dot(offset.normalize_or_zero()) > 0.4;
    let filter = SpatialQueryFilter::from_excluded_entities([entity]);
    let sees = it.mode != Mode::Retreat
        && distance < range
        && in_view
        && Dir3::new(offset).is_ok_and(|dir| {
            spatial
                .cast_ray(me, dir, range, true, &filter)
                .is_some_and(|hit| hit.entity == player.0)
        });

    let noise_at = heard
        .iter()
        .find(|(at, radius)| me.distance(*at) < *radius)
        .map(|(at, _)| Vec3::new(at.x, me.y, at.z));

    it.timer -= dt;
    let before = it.mode;
    if sees && !matches!(it.mode, Mode::Attack | Mode::Retreat) {
        it.mode = Mode::Chase;
        it.target = target;
        it.lost = 0.0;
    } else if let Some(at) = noise_at {
        if matches!(
            it.mode,
            Mode::Idle | Mode::Patrol | Mode::Search | Mode::Investigate
        ) {
            it.mode = Mode::Investigate;
            it.target = at;
        }
    }

    let arrived = Vec2::new(me.x - it.target.x, me.z - it.target.z).length() < 0.6;
    let speed = match it.mode {
        Mode::Idle => {
            if it.timer <= 0.0 {
                let n = random(&mut it.seed, nav::NODES.len());
                // Hanya pilih tujuan yang bisa dicapai
                if nav::path(nav::nearest(me.x, me.z), n, opened(&game)).is_some() {
                    it.target = Vec3::new(nav::NODES[n].0, me.y, nav::NODES[n].1);
                    it.mode = Mode::Patrol;
                    it.timer = 14.0;
                }
            }
            0.0
        }
        Mode::Patrol => {
            if arrived || it.timer <= 0.0 {
                it.mode = Mode::Idle;
                it.timer = 2.0 + random(&mut it.seed, 3) as f32;
            }
            1.2
        }
        Mode::Investigate => {
            if arrived {
                it.mode = Mode::Search;
                it.timer = 8.0;
            }
            1.9
        }
        Mode::Search => {
            if it.timer <= 0.0 {
                it.mode = Mode::Patrol;
                it.timer = 10.0;
            } else if arrived {
                let dx = random(&mut it.seed, 5) as f32 - 2.0;
                let dz = random(&mut it.seed, 5) as f32 - 2.0;
                it.target = me + Vec3::new(dx, 0.0, dz);
            }
            1.4
        }
        Mode::Chase => {
            it.chased += dt;
            if !sees {
                it.lost += dt;
            }
            if sees && distance < 1.1 {
                it.mode = Mode::Attack;
                it.timer = 0.7;
                sfx.0.push((Sfx::Growl, Some(me)));
            } else if it.lost > 2.5 {
                it.mode = Mode::Search;
                it.timer = 9.0;
            } else if it.chased > 18.0 {
                // Menyerah: memberi pemain kesempatan bernapas
                it.mode = Mode::Retreat;
                it.timer = 10.0;
            }
            // Lebih lambat dari lari pemain (4.6)
            3.5
        }
        Mode::Attack => {
            if it.timer <= 0.0 {
                if sees && distance < 1.4 {
                    let safe = Vec3::new(0.0, SPAWN.y, 4.0);
                    // Lewat commands: SpatialQuery sedang membaca Position
                    commands
                        .entity(player.0)
                        .insert((Transform::from_translation(safe), Position(safe)));
                    player.2.yaw = 0.0;
                    game.battery = game.battery.max(40.0);
                    commands.entity(entity).despawn();
                    *away = 12.0;
                    emit("caught", "");
                    return;
                }
                it.mode = Mode::Chase;
            }
            0.0
        }
        Mode::Retreat => {
            let (x, z) = nav::NODES[if game.has(PINTU_KANTOR) { 4 } else { 1 }];
            it.target = Vec3::new(x, me.y, z);
            if it.timer <= 0.0 {
                it.mode = Mode::Idle;
                it.timer = 3.0;
            }
            2.0
        }
    };
    if it.mode != Mode::Chase && it.mode != Mode::Attack {
        it.chased = 0.0;
    }
    if before != Mode::Chase && it.mode == Mode::Chase {
        sfx.0.push((Sfx::Growl, Some(me)));
    }

    // Saat terlihat, kejar lurus. Selain itu ikuti graf.
    let next = if sees && it.mode == Mode::Chase {
        target
    } else {
        waypoint(me, it.target, &game)
    };
    let heading = Vec3::new(next.x - me.x, 0.0, next.z - me.z).normalize_or_zero();
    velocity.x = heading.x * speed;
    velocity.z = heading.z * speed;

    // Tersangkut perabot: cari tujuan lain
    it.stuck += dt;
    if it.stuck > 1.5 {
        if speed > 0.0 && me.distance(it.previous) < 0.3 && it.mode != Mode::Chase {
            it.mode = Mode::Idle;
            it.timer = 0.5;
        }
        it.previous = me;
        it.stuck = 0.0;
    }

    if heading != Vec3::ZERO {
        if let Ok(mut shape) = body.single_mut() {
            let wanted = Quat::from_rotation_y(f32::atan2(-heading.x, -heading.z));
            shape.rotation = shape.rotation.slerp(wanted, (dt * 6.0).min(1.0));
        }
    }

    it.step -= dt * speed;
    if it.step <= 0.0 && speed > 0.0 {
        it.step = 1.3;
        sfx.0.push((Sfx::Step, Some(me)));
    }

    // Detak jantung dan tepi layar merah sesuai ancaman
    let threat = match it.mode {
        Mode::Chase | Mode::Attack => 100,
        _ => ((1.0 - distance / 8.0).max(0.0) * 6.0) as i32 * 10,
    };
    let beat = if threat >= 100 { 0.55 } else { 1.0 };
    if threat >= 30 && (time.elapsed_secs() % beat) < dt {
        sfx.0.push((Sfx::Heart, None));
    }
    if *danger != threat {
        *danger = threat;
        emit("danger", &threat.to_string());
    }
}

/// Gerakan patah-patah: waktu dibulatkan agar terasa tidak alami.
fn twitch(time: Res<Time>, mut limbs: Query<(&Limb, &mut Transform)>) {
    let t = (time.elapsed_secs() * 9.0).floor() / 9.0;
    for (limb, mut transform) in &mut limbs {
        transform.rotation = Quat::from_rotation_x((t * 5.0 + limb.0).sin() * 0.45);
    }
}

pub struct MonsterPlugin;

impl Plugin for MonsterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, (think, twitch));
    }
}
