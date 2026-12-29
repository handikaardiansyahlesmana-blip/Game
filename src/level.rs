//! Chapter 1: halaman, lobby, kantor, gudang, dan lorong utara ARK-09.
use avian3d::prelude::*;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::GlobalAmbientLight,
    math::Affine2,
    mesh::{MeshVertexAttribute, VertexAttributeValues},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::state::*;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Kind {
    Log,
    Memo,
    Foto,
    Kunci,
    Sekering,
    Baterai,
    PintuKantor,
    PintuGudang,
    PintuUtara,
    Radio,
    Panel,
}

#[derive(Component)]
pub struct Door {
    pub hinge: Vec3,
    pub turned: f32,
    pub open: bool,
}

#[derive(Component)]
pub struct Lamp {
    pub base: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct Chair;

#[derive(Component)]
pub struct Shadow;

#[derive(Component)]
pub struct Dust(pub Vec3);

pub fn world_uv(mesh: &mut Mesh, center: Vec3) {
    let read = |mesh: &Mesh, attribute: MeshVertexAttribute| -> Vec<[f32; 3]> {
        mesh.attribute(attribute)
            .and_then(VertexAttributeValues::as_float3)
            .map(<[[f32; 3]]>::to_vec)
            .unwrap_or_default()
    };
    let positions = read(mesh, Mesh::ATTRIBUTE_POSITION);
    let normals = read(mesh, Mesh::ATTRIBUTE_NORMAL);
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .zip(&normals)
        .map(|(p, n)| {
            let w = Vec3::from_array(*p) + center;
            if n[0].abs() > 0.5 {
                [w.z, w.y]
            } else if n[1].abs() > 0.5 {
                [w.x, w.z]
            } else {
                [w.x, w.y]
            }
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}

struct Builder<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
}

impl Builder<'_, '_, '_> {
    /// Kotak dengan UV sesuai ukuran dunia agar tekstur tidak melar.
    fn mesh(&mut self, size: Vec3, center: Vec3) -> Handle<Mesh> {
        let mut mesh = Mesh::from(Cuboid::new(size.x, size.y, size.z));
        world_uv(&mut mesh, center);
        if let Err(error) = mesh.generate_tangents() {
            warn!("Tangent gagal dibuat: {error}");
        }
        self.meshes.add(mesh)
    }

    fn deco(&mut self, size: Vec3, center: Vec3, mat: &Handle<StandardMaterial>) -> Entity {
        let mesh = self.mesh(size, center);
        self.commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(center),
            ))
            .id()
    }

    fn solid(&mut self, size: Vec3, center: Vec3, mat: &Handle<StandardMaterial>) -> Entity {
        let e = self.deco(size, center, mat);
        self.commands
            .entity(e)
            .insert((RigidBody::Static, Collider::cuboid(size.x, size.y, size.z)));
        e
    }

    fn door(
        &mut self,
        size: Vec3,
        center: Vec3,
        hinge: Vec3,
        kind: Kind,
        mat: &Handle<StandardMaterial>,
    ) {
        let e = self.solid(size, center, mat);
        self.commands.entity(e).insert((
            kind,
            Door {
                hinge,
                turned: 0.0,
                open: false,
            },
        ));
    }
}

fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 1023) as f32 / 1023.0
}

/// Noise halus yang menyambung di tepi tekstur.
fn noise(x: f32, y: f32, cells: u32, seed: u32) -> f32 {
    let (fx, fy) = (x * cells as f32, y * cells as f32);
    let (ix, iy) = (fx as u32, fy as u32);
    let (tx, ty) = (fx.fract(), fy.fract());
    let at = |a: u32, b: u32| hash(a % cells, b % cells, seed);
    let top = at(ix, iy).lerp(at(ix + 1, iy), tx);
    let bottom = at(ix, iy + 1).lerp(at(ix + 1, iy + 1), tx);
    top.lerp(bottom, ty)
}

fn stain(u: f32, v: f32, seed: u32) -> f32 {
    noise(u, v, 4, seed) * 0.6 + noise(u, v, 16, seed + 1) * 0.4
}

fn crack(u: f32, v: f32, seed: u32) -> bool {
    (noise(u, v, 8, seed + 3) - 0.5).abs() < 0.012
}

/// Normal map dari tinggi yang sama, agar retakan tampak cekung.
fn normal_map(images: &mut Assets<Image>, seed: u32, cracks: bool) -> Handle<Image> {
    const N: u32 = 128;
    let height = |x: u32, y: u32| {
        let (u, v) = ((x % N) as f32 / N as f32, (y % N) as f32 / N as f32);
        let dent = if cracks && crack(u, v, seed) {
            0.5
        } else {
            0.0
        };
        stain(u, v, seed) + hash(x % N, y % N, seed + 2) * 0.08 - dent
    };
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let dx = height(x + 1, y) - height(x + N - 1, y);
            let dy = height(x, y + 1) - height(x, y + N - 1);
            let n = Vec3::new(-dx * 2.0, -dy * 2.0, 1.0).normalize();
            for c in n.to_array() {
                data.push(((c * 0.5 + 0.5) * 255.0) as u8);
            }
            data.push(255);
        }
    }
    repeating(images, data, TextureFormat::Rgba8Unorm)
}

fn repeating(images: &mut Assets<Image>, data: Vec<u8>, format: TextureFormat) -> Handle<Image> {
    let mut image = Image::new_fill(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    images.add(image)
}

/// Tekstur prosedural 128x128: noda, butiran, dan retakan.
fn texture(images: &mut Assets<Image>, color: [f32; 3], seed: u32, cracks: bool) -> Handle<Image> {
    const N: u32 = 128;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let mut light = 0.55 + stain(u, v, seed) * 0.6 + (hash(x, y, seed + 2) - 0.5) * 0.15;
            if cracks && crack(u, v, seed) {
                light *= 0.35;
            }
            for c in color {
                data.push((c * light * 255.0).clamp(0.0, 255.0) as u8);
            }
            data.push(255);
        }
    }
    repeating(images, data, TextureFormat::Rgba8UnormSrgb)
}

fn surface(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
    normal: Option<Handle<Image>>,
    roughness: f32,
    metallic: f32,
    scale: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        normal_map_texture: normal,
        perceptual_roughness: roughness,
        metallic,
        uv_transform: Affine2::from_scale(Vec2::splat(scale)),
        ..default()
    })
}

fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let t = texture(&mut images, [0.42, 0.45, 0.38], 10, true);
    let n = normal_map(&mut images, 10, true);
    let wall = surface(&mut materials, t, Some(n.clone()), 0.9, 0.0, 0.5);
    let t = texture(&mut images, [0.20, 0.19, 0.18], 20, true);
    let n = normal_map(&mut images, 20, true);
    let floor = surface(&mut materials, t, Some(n.clone()), 0.35, 0.0, 0.5);
    let t = texture(&mut images, [0.16, 0.17, 0.13], 30, false);
    let n = normal_map(&mut images, 30, false);
    let ground = surface(&mut materials, t, Some(n.clone()), 0.95, 0.0, 0.4);
    let t = texture(&mut images, [0.34, 0.24, 0.15], 40, false);
    let n = normal_map(&mut images, 40, false);
    let wood = surface(&mut materials, t, Some(n.clone()), 0.75, 0.0, 1.0);
    let t = texture(&mut images, [0.42, 0.22, 0.12], 50, true);
    let n = normal_map(&mut images, 50, true);
    let rust = surface(&mut materials, t, Some(n.clone()), 0.6, 0.6, 1.0);
    let t = texture(&mut images, [0.72, 0.68, 0.55], 60, false);
    let paper = surface(&mut materials, t, None, 1.0, 0.0, 2.0);
    let black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.01, 0.01, 0.01),
        perceptual_roughness: 1.0,
        ..default()
    });
    let water = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.03, 0.035),
        perceptual_roughness: 0.08,
        reflectance: 0.9,
        ..default()
    });
    let brass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.62, 0.2),
        metallic: 0.8,
        perceptual_roughness: 0.3,
        emissive: LinearRgba::rgb(0.05, 0.035, 0.0),
        ..default()
    });
    let green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.35, 0.15),
        emissive: LinearRgba::rgb(0.0, 0.3, 0.05),
        ..default()
    });

    // Disimpan agar normal map bisa dimatikan di preset Low
    let relief = [&wall, &floor, &ground, &wood, &rust].map(|h| {
        let normal = materials.get(h).and_then(|m| m.normal_map_texture.clone());
        (h.clone(), normal)
    });
    commands.insert_resource(Relief(relief));
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.65, 0.55),
        emissive: LinearRgba::rgb(0.5, 0.55, 0.4),
        ..default()
    });
    crate::decor::build(
        &mut commands,
        &mut meshes,
        [
            wall.clone(),
            wood.clone(),
            rust.clone(),
            paper.clone(),
            black.clone(),
            glow,
        ],
    );

    let mut b = Builder {
        commands: &mut commands,
        meshes: &mut meshes,
    };
    let v = Vec3::new;

    // Lantai dan langit-langit
    b.solid(v(24.0, 0.2, 34.0), v(0.0, -0.1, 0.0), &ground);
    b.deco(v(12.0, 0.02, 12.0), v(0.0, 0.01, 0.0), &floor);
    b.deco(v(5.0, 0.02, 6.0), v(-8.5, 0.01, 0.0), &floor);
    b.deco(v(5.0, 0.02, 6.0), v(8.5, 0.01, 0.0), &floor);
    b.deco(v(3.0, 0.02, 10.0), v(0.0, 0.01, -11.0), &floor);
    for (size, center) in [
        (v(12.4, 0.2, 12.4), v(0.0, 3.1, 0.0)),
        (v(5.0, 0.2, 6.4), v(-8.6, 3.1, 0.0)),
        (v(5.0, 0.2, 6.4), v(8.6, 3.1, 0.0)),
        (v(3.4, 0.2, 10.0), v(0.0, 3.1, -11.2)),
    ] {
        b.deco(size, center, &wall);
    }

    // Dinding (celah = pintu)
    for (size, center) in [
        // depan
        (v(4.9, 3.0, 0.3), v(-3.65, 1.5, 6.0)),
        (v(4.9, 3.0, 0.3), v(3.65, 1.5, 6.0)),
        // barat dan timur lobby
        (v(0.3, 3.0, 5.3), v(-6.0, 1.5, -3.35)),
        (v(0.3, 3.0, 5.3), v(-6.0, 1.5, 3.35)),
        (v(0.3, 3.0, 5.3), v(6.0, 1.5, -3.35)),
        (v(0.3, 3.0, 5.3), v(6.0, 1.5, 3.35)),
        // utara
        (v(5.3, 3.0, 0.3), v(-3.35, 1.5, -6.0)),
        (v(5.3, 3.0, 0.3), v(3.35, 1.5, -6.0)),
        // kantor
        (v(0.3, 3.0, 6.0), v(-11.0, 1.5, 0.0)),
        (v(5.0, 3.0, 0.3), v(-8.5, 1.5, -3.0)),
        (v(5.0, 3.0, 0.3), v(-8.5, 1.5, 3.0)),
        // gudang
        (v(0.3, 3.0, 6.0), v(11.0, 1.5, 0.0)),
        (v(5.0, 3.0, 0.3), v(8.5, 1.5, -3.0)),
        (v(5.0, 3.0, 0.3), v(8.5, 1.5, 3.0)),
        // lorong
        (v(0.3, 3.0, 10.0), v(-1.6, 1.5, -11.0)),
        (v(0.3, 3.0, 10.0), v(1.6, 1.5, -11.0)),
        (v(3.4, 3.0, 0.3), v(0.0, 1.5, -16.0)),
        // pagar halaman
        (v(0.3, 2.0, 11.0), v(-9.0, 1.0, 11.5)),
        (v(0.3, 2.0, 11.0), v(9.0, 1.0, 11.5)),
        (v(18.0, 2.0, 0.3), v(0.0, 1.0, 17.0)),
        (v(3.0, 2.0, 0.3), v(-7.5, 1.0, 6.0)),
        (v(3.0, 2.0, 0.3), v(7.5, 1.0, 6.0)),
    ] {
        b.solid(size, center, &wall);
    }

    // Pintu
    b.door(
        v(0.16, 2.9, 1.4),
        v(-6.0, 1.45, 0.0),
        v(-6.0, 1.45, -0.7),
        Kind::PintuKantor,
        &wood,
    );
    b.door(
        v(0.16, 2.9, 1.4),
        v(6.0, 1.45, 0.0),
        v(6.0, 1.45, -0.7),
        Kind::PintuGudang,
        &rust,
    );
    b.door(
        v(1.4, 2.9, 0.16),
        v(0.0, 1.45, -6.0),
        v(-0.7, 1.45, -6.0),
        Kind::PintuUtara,
        &rust,
    );

    // Perabot lobby
    b.solid(v(3.0, 1.0, 0.8), v(-2.8, 0.5, -3.2), &wood);
    let seat = b.solid(v(0.8, 0.45, 0.8), v(3.6, 0.22, 2.8), &wood);
    b.commands.entity(seat).insert(Chair);
    let back = b.solid(v(0.8, 0.8, 0.1), v(3.6, 0.85, 3.2), &wood);
    b.commands.entity(back).insert(Chair);
    b.solid(v(1.2, 2.2, 0.5), v(5.4, 1.1, -4.6), &rust);
    b.solid(v(2.2, 0.35, 0.7), v(-4.4, 0.18, 4.6), &wood);
    // Kantor, gudang, halaman
    b.solid(v(1.0, 0.85, 2.0), v(-10.2, 0.42, 0.0), &wood);
    b.solid(v(0.6, 1.8, 1.4), v(-7.0, 0.9, -2.5), &rust);
    b.solid(v(3.6, 0.9, 0.7), v(8.8, 0.45, -2.4), &wood);
    b.solid(v(1.0, 1.0, 1.0), v(10.0, 0.5, 2.2), &wood);
    b.solid(v(0.9, 0.7, 0.9), v(8.8, 0.35, 2.3), &wood);
    b.solid(v(0.15, 1.1, 0.15), v(2.5, 0.55, 12.0), &rust);
    b.solid(v(4.0, 0.9, 1.8), v(-5.0, 0.45, 12.0), &rust);
    b.deco(v(2.2, 0.7, 1.7), v(-5.3, 1.25, 12.0), &rust);

    // Puing, kabel menggantung, genangan
    for i in 0..36 {
        let x = hash(i, 1, 7) * 11.0 - 5.5;
        let z = hash(i, 2, 7) * 11.0 - 5.5;
        let s = 0.05 + hash(i, 3, 7) * 0.2;
        let mat = if i % 3 == 0 { &paper } else { &wall };
        let h = if i % 3 == 0 { 0.015 } else { s * 0.5 };
        let e = b.deco(v(s, h, s * 1.4), v(x, 0.02 + h / 2.0, z), mat);
        b.commands.entity(e).insert(
            Transform::from_xyz(x, 0.02 + h / 2.0, z)
                .with_rotation(Quat::from_rotation_y(hash(i, 4, 7) * 6.28)),
        );
    }
    for i in 0..10 {
        let x = hash(i, 5, 9) * 10.0 - 5.0;
        let z = hash(i, 6, 9) * 10.0 - 5.0;
        let len = 0.4 + hash(i, 7, 9) * 1.1;
        b.deco(v(0.025, len, 0.025), v(x, 3.0 - len / 2.0, z), &black);
    }
    for (size, center) in [
        (v(2.4, 0.005, 1.4), v(1.5, 0.025, 1.0)),
        (v(1.2, 0.005, 2.0), v(-3.0, 0.025, 0.8)),
        (v(1.8, 0.005, 1.0), v(0.3, 0.025, -9.0)),
        (v(3.0, 0.005, 2.0), v(1.0, 0.008, 10.0)),
    ] {
        b.deco(size, center, &water);
    }

    // Benda interaktif (punya collider agar terkena raycast)
    for (size, center, mat, kind) in [
        (v(0.3, 0.02, 0.4), v(-2.4, 1.02, -3.1), &paper, Kind::Log),
        (v(0.3, 0.02, 0.4), v(-10.1, 0.87, 0.7), &paper, Kind::Memo),
        (v(0.3, 0.3, 0.04), v(2.5, 1.25, 12.0), &paper, Kind::Foto),
        (v(0.22, 0.05, 0.09), v(3.6, 0.48, 2.7), &brass, Kind::Kunci),
        (
            v(0.14, 0.14, 0.3),
            v(8.0, 0.98, -2.3),
            &brass,
            Kind::Sekering,
        ),
        (
            v(0.16, 0.22, 0.16),
            v(9.6, 1.02, -2.3),
            &green,
            Kind::Baterai,
        ),
        (
            v(0.35, 0.4, 0.7),
            v(-10.15, 1.06, -0.3),
            &green,
            Kind::Radio,
        ),
        (v(0.9, 1.1, 0.18), v(2.6, 1.4, -5.76), &rust, Kind::Panel),
    ] {
        let e = b.solid(size, center, mat);
        b.commands.entity(e).insert(kind);
    }

    // Sosok bayangan, muncul lewat event
    let figure = b.meshes.add(Capsule3d::new(0.22, 1.5));
    b.commands.spawn((
        Mesh3d(figure),
        MeshMaterial3d(black.clone()),
        Transform::from_xyz(0.0, 1.0, -15.0),
        Visibility::Hidden,
        Shadow,
    ));

    // Debu di udara
    let speck = b.meshes.add(Cuboid::new(0.008, 0.008, 0.008));
    let speck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.6, 0.55),
        ..default()
    });
    for i in 0..70 {
        let p = v(
            hash(i, 1, 3) * 10.0 - 5.0,
            0.4 + hash(i, 2, 3) * 2.2,
            hash(i, 3, 3) * 10.0 - 5.0,
        );
        b.commands.spawn((
            Mesh3d(speck.clone()),
            MeshMaterial3d(speck_mat.clone()),
            Transform::from_translation(p),
            Dust(p),
        ));
    }

    // Lampu
    for (i, (pos, base, color)) in [
        (v(0.0, 2.7, 0.0), 45_000.0, Color::srgb(0.75, 0.85, 0.7)),
        (v(-8.5, 2.7, 0.0), 18_000.0, Color::srgb(1.0, 0.65, 0.35)),
        (v(8.5, 2.7, 0.0), 10_000.0, Color::srgb(0.6, 0.7, 1.0)),
        (v(0.0, 2.7, -11.0), 14_000.0, Color::srgb(1.0, 0.25, 0.2)),
        (v(0.0, 2.8, 6.8), 30_000.0, Color::srgb(0.6, 0.7, 0.9)),
    ]
    .into_iter()
    .enumerate()
    {
        b.commands.spawn((
            PointLight {
                color,
                intensity: base,
                range: 11.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos),
            Lamp {
                base,
                phase: i as f32 * 1.7,
            },
        ));
    }
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.45, 0.55, 0.8),
            illuminance: 120.0,
            ..default()
        },
        Transform::from_xyz(4.0, 10.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[derive(Resource)]
struct Relief([(Handle<StandardMaterial>, Option<Handle<Image>>); 5]);

fn relief(
    settings: Res<Settings>,
    saved: Res<Relief>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !settings.is_changed() {
        return;
    }
    for (handle, normal) in &saved.0 {
        if let Some(mut material) = materials.get_mut(handle) {
            material.normal_map_texture = if settings.quality > 0 {
                normal.clone()
            } else {
                None
            };
        }
    }
}

fn ambient(settings: Res<Settings>, mut light: ResMut<GlobalAmbientLight>) {
    if settings.is_changed() {
        light.color = Color::srgb(0.55, 0.65, 0.8);
        light.brightness = 35.0 * settings.brightness;
    }
}

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build)
            .add_systems(Update, (ambient, relief));
    }
}
