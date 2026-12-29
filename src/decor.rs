//! Detail lingkungan. Semua bagian dengan material sama digabung menjadi satu
//! mesh agar jumlah draw call tetap kecil di HP.
use avian3d::prelude::*;
use bevy::prelude::*;

use crate::level::world_uv;

#[derive(Clone, Copy)]
pub enum Mat {
    Wall,
    Wood,
    Rust,
    Paper,
    Black,
    Glow,
}

pub const MATS: usize = 6;

#[derive(Default)]
struct Batch {
    merged: [Option<Mesh>; MATS],
}

impl Batch {
    fn add(&mut self, mat: Mat, mesh: Mesh) {
        match &mut self.merged[mat as usize] {
            Some(all) => {
                if let Err(error) = all.merge(&mesh) {
                    warn!("Gagal menggabung mesh: {error}");
                }
            }
            empty => *empty = Some(mesh),
        }
    }

    fn cube(&mut self, mat: Mat, size: [f32; 3], at: [f32; 3]) {
        self.turned(mat, size, at, Quat::IDENTITY);
    }

    fn turned(&mut self, mat: Mat, size: [f32; 3], at: [f32; 3], rotation: Quat) {
        let mesh = Mesh::from(Cuboid::new(size[0], size[1], size[2]));
        let place = Transform::from_translation(Vec3::from_array(at)).with_rotation(rotation);
        self.add(mat, mesh.transformed_by(place));
    }

    fn pipe(&mut self, mat: Mat, radius: f32, length: f32, at: [f32; 3], rotation: Quat) {
        let mesh = Mesh::from(Cylinder::new(radius, length));
        let place = Transform::from_translation(Vec3::from_array(at)).with_rotation(rotation);
        self.add(mat, mesh.transformed_by(place));
    }
}

fn blocker(commands: &mut Commands, size: Vec3, at: Vec3) {
    commands.spawn((
        Transform::from_translation(at),
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
    ));
}

/// Tangga rusak di sisi barat lobby, lengkap dengan pegangan.
fn stairs(b: &mut Batch) {
    for i in 0..12 {
        let y = 0.2 + i as f32 * 0.24;
        let z = -1.7 - i as f32 * 0.34;
        // Satu anak tangga hilang
        if i != 7 {
            b.cube(Mat::Wood, [1.2, 0.07, 0.36], [-5.25, y, z]);
        }
        b.cube(Mat::Wood, [1.2, 0.2, 0.04], [-5.25, y - 0.12, z + 0.17]);
        b.cube(Mat::Wood, [0.05, 0.9, 0.05], [-4.63, y + 0.45, z]);
    }
    let slope = Quat::from_rotation_x((0.24_f32 / 0.34).atan());
    b.turned(Mat::Wood, [0.09, 0.08, 4.8], [-4.63, 2.47, -3.57], slope);
    b.turned(Mat::Rust, [0.08, 0.25, 4.8], [-4.68, 1.4, -3.57], slope);
    b.cube(Mat::Wood, [0.14, 1.3, 0.14], [-4.63, 0.65, -1.5]);
    // Papan jatuh yang menutup jalan naik
    b.turned(
        Mat::Wood,
        [1.6, 0.14, 0.05],
        [-5.15, 0.75, -1.45],
        Quat::from_rotation_z(0.35),
    );
}

fn structure(b: &mut Batch) {
    // Balok langit-langit
    for z in [-4.0, -1.3, 1.3, 4.0] {
        b.cube(Mat::Wood, [11.7, 0.18, 0.22], [0.0, 2.91, z]);
    }
    for z in [-7.5, -10.0, -12.5, -15.0] {
        b.cube(Mat::Rust, [2.9, 0.12, 0.14], [0.0, 2.94, z]);
    }
    // Lis bawah dinding
    for x in [-5.82, 5.82] {
        for z in [-3.35, 3.35] {
            b.cube(Mat::Wood, [0.06, 0.16, 5.2], [x, 0.08, z]);
        }
    }
    // Kusen pintu barat, timur, utara
    for x in [-5.82, 5.82] {
        for z in [-0.76, 0.76] {
            b.cube(Mat::Wood, [0.1, 2.95, 0.12], [x, 1.47, z]);
        }
        b.cube(Mat::Wood, [0.1, 0.14, 1.65], [x, 2.93, 0.0]);
    }
    for x in [-0.76, 0.76] {
        b.cube(Mat::Rust, [0.12, 2.95, 0.1], [x, 1.47, -5.82]);
    }
    b.cube(Mat::Rust, [1.65, 0.14, 0.1], [0.0, 2.93, -5.82]);
    // Pipa
    let along_x = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let along_z = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    b.pipe(Mat::Rust, 0.07, 11.7, [0.0, 2.65, -5.72], along_x);
    b.pipe(Mat::Rust, 0.045, 11.7, [0.0, 2.48, -5.75], along_x);
    b.pipe(Mat::Rust, 0.06, 9.8, [1.35, 2.6, -11.0], along_z);
    b.pipe(Mat::Rust, 0.04, 9.8, [-1.37, 2.4, -11.0], along_z);
    b.pipe(Mat::Rust, 0.07, 3.0, [5.72, 1.5, -5.6], Quat::IDENTITY);
    // Rumah lampu
    for (x, z) in [(0.0, 0.0), (-8.5, 0.0), (8.5, 0.0), (0.0, -11.0)] {
        b.cube(Mat::Black, [0.02, 0.2, 0.02], [x, 2.92, z]);
        b.cube(Mat::Rust, [0.7, 0.08, 0.3], [x, 2.84, z]);
        b.cube(Mat::Glow, [0.6, 0.02, 0.18], [x, 2.79, z]);
    }
}

fn furniture(b: &mut Batch) {
    // Laci dan papan meja resepsionis
    b.cube(Mat::Wood, [3.2, 0.07, 0.95], [-2.8, 0.965, -3.2]);
    for i in 0..3 {
        let x = -3.7 + i as f32 * 0.9;
        b.cube(Mat::Rust, [0.75, 0.3, 0.02], [x, 0.65, -2.79]);
        b.cube(Mat::Black, [0.18, 0.04, 0.03], [x, 0.66, -2.77]);
    }
    // Lemari arsip di lobby
    for i in 0..4 {
        let y = 0.35 + i as f32 * 0.5;
        b.cube(Mat::Black, [0.02, 0.02, 0.46], [4.79, y + 0.2, -4.6]);
        b.cube(Mat::Paper, [0.02, 0.05, 0.16], [4.78, y, -4.6]);
    }
    // Rak dinding timur, rak kantor, rak gudang
    for level in 0..3 {
        let y = 0.6 + level as f32 * 0.6;
        b.cube(Mat::Wood, [0.3, 0.04, 2.2], [5.68, y, 3.6]);
        b.cube(Mat::Wood, [2.2, 0.04, 0.35], [-8.8, y, 2.65]);
        b.cube(Mat::Rust, [0.5, 0.04, 2.0], [10.55, y, -0.2]);
        for i in 0..6 {
            let n = (level * 6 + i) as f32;
            let h = 0.18 + (n * 1.7).sin().abs() * 0.2;
            let mat = if i % 3 == 0 { Mat::Paper } else { Mat::Rust };
            b.cube(
                mat,
                [0.2, h, 0.1],
                [5.68, y + h / 2.0, 2.7 + i as f32 * 0.34],
            );
            b.cube(
                mat,
                [0.11, h, 0.24],
                [-9.7 + i as f32 * 0.34, y + h / 2.0, 2.65],
            );
            if i % 2 == 0 {
                b.cube(
                    Mat::Wood,
                    [0.35, 0.25, 0.3],
                    [10.55, y + 0.15, -1.0 + i as f32 * 0.3],
                );
            }
        }
    }
    // Tong di gudang
    for (x, z) in [(6.7, 2.4), (7.4, 2.5)] {
        b.pipe(Mat::Rust, 0.32, 0.95, [x, 0.48, z], Quat::IDENTITY);
    }
    // Brankar di lorong
    b.cube(Mat::Paper, [0.55, 0.08, 1.9], [-1.18, 0.72, -12.6]);
    b.cube(Mat::Rust, [0.6, 0.05, 1.95], [-1.18, 0.66, -12.6]);
    for x in [-1.43, -0.93] {
        for z in [-13.45, -11.75] {
            b.cube(Mat::Rust, [0.04, 0.64, 0.04], [x, 0.32, z]);
        }
    }
    // Kertas menempel dan papan pengumuman
    b.cube(Mat::Wood, [0.03, 1.0, 1.6], [-10.82, 1.8, 0.2]);
    for i in 0..7 {
        let t = i as f32;
        let tilt = Quat::from_rotation_x((t * 2.3).sin() * 0.25);
        b.turned(
            Mat::Paper,
            [0.01, 0.26, 0.19],
            [-10.79, 1.65 + (t * 1.9).sin() * 0.3, -0.45 + t * 0.22],
            tilt,
        );
    }
    // Cat mengelupas dan noda
    for i in 0..26 {
        let t = i as f32;
        let along = (t * 2.39).sin() * 5.0;
        let y = 0.5 + (t * 1.31).cos().abs() * 1.9;
        let w = 0.12 + (t * 0.77).sin().abs() * 0.5;
        let h = 0.08 + (t * 1.13).cos().abs() * 0.35;
        let mat = if i % 4 == 0 { Mat::Black } else { Mat::Wall };
        let tilt = (t * 3.1).sin() * 0.5;
        if i % 2 == 0 {
            let x = if i % 4 == 0 { -5.845 } else { 5.845 };
            let z = if along.abs() < 1.3 {
                along + 2.6
            } else {
                along
            };
            b.turned(mat, [0.008, h, w], [x, y, z], Quat::from_rotation_x(tilt));
        } else {
            let x = if along.abs() < 1.3 {
                along + 2.6
            } else {
                along
            };
            b.turned(
                mat,
                [w, h, 0.008],
                [x, y, 5.845],
                Quat::from_rotation_z(tilt),
            );
        }
    }
}

fn outside(b: &mut Batch) {
    // Jendela gelap di muka gedung
    for x in [-4.5, -2.8, 2.8, 4.5] {
        b.cube(Mat::Black, [1.0, 1.2, 0.04], [x, 1.8, 6.17]);
        b.cube(Mat::Wood, [1.15, 0.08, 0.1], [x, 1.16, 6.19]);
        b.cube(Mat::Wood, [0.05, 1.2, 0.06], [x, 1.8, 6.19]);
        b.turned(
            Mat::Wood,
            [1.2, 0.12, 0.04],
            [x, 1.9, 6.22],
            Quat::from_rotation_z(x.sin() * 0.4),
        );
    }
    // Papan nama ARK-09
    b.cube(Mat::Rust, [2.2, 0.45, 0.08], [0.0, 3.35, 6.2]);
    for i in 0..6 {
        b.cube(
            Mat::Paper,
            [0.2, 0.26, 0.01],
            [-0.7 + i as f32 * 0.28, 3.35, 6.25],
        );
    }
    // Pohon mati
    for (x, z) in [(-7.0, 9.5), (6.5, 10.5), (7.5, 15.0), (-6.5, 15.5)] {
        b.pipe(Mat::Wood, 0.16, 3.2, [x, 1.6, z], Quat::IDENTITY);
        for i in 0..4 {
            let t = i as f32 + x;
            let rotation = Quat::from_euler(EulerRot::YXZ, t * 1.7, 0.0, 0.9);
            let at = Vec3::new(x, 2.0 + i as f32 * 0.4, z) + rotation * Vec3::Y * 0.55;
            b.pipe(Mat::Wood, 0.04, 1.2, at.to_array(), rotation);
        }
    }
    // Tiang pagar
    for i in 0..10 {
        let x = -8.8 + i as f32 * 1.95;
        b.cube(Mat::Rust, [0.1, 2.3, 0.1], [x, 1.15, 16.82]);
    }
}

pub fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: [Handle<StandardMaterial>; MATS],
) {
    let mut batch = Batch::default();
    stairs(&mut batch);
    structure(&mut batch);
    furniture(&mut batch);
    outside(&mut batch);

    for (merged, material) in batch.merged.into_iter().zip(materials) {
        let Some(mut mesh) = merged else { continue };
        world_uv(&mut mesh, Vec3::ZERO);
        if let Err(error) = mesh.generate_tangents() {
            warn!("Tangent gagal dibuat: {error}");
        }
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material)));
    }

    // Penghalang tak terlihat untuk benda besar
    blocker(
        commands,
        Vec3::new(1.35, 2.0, 4.4),
        Vec3::new(-5.2, 1.0, -3.6),
    );
    blocker(
        commands,
        Vec3::new(0.35, 1.9, 2.2),
        Vec3::new(5.68, 0.95, 3.6),
    );
    blocker(
        commands,
        Vec3::new(2.2, 1.9, 0.38),
        Vec3::new(-8.8, 0.95, 2.65),
    );
    blocker(
        commands,
        Vec3::new(0.55, 1.9, 2.0),
        Vec3::new(10.55, 0.95, -0.2),
    );
    blocker(
        commands,
        Vec3::new(1.35, 0.95, 0.65),
        Vec3::new(7.05, 0.48, 2.45),
    );
    blocker(
        commands,
        Vec3::new(0.6, 0.76, 1.95),
        Vec3::new(-1.18, 0.38, -12.6),
    );
}
