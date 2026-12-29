//! Raycast interaksi, inventory, puzzle, pintu, serta simpan dan muat.
use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{bridge::*, level::*, player::*, state::*};

const RADIO_BENAR: &str = "91.7";
const KODE_BENAR: &str = "0412";

const LOG: &str = "LOG JAGA, 3 November 1998\n\nSubjek menolak tidur. Ia terus memutar radio di angka SEMBILAN PULUH SATU koma sesuatu.\n\nKunci kantor kutaruh di kursi tunggu. Jangan sampai dia mengambilnya lagi.";
const MEMO: &str = "MEMO ARK-09\n\nPercobaan 7: frekuensi pembawa dinaikkan ke koma tujuh MHz. Subjek mulai mengingat hal yang tidak pernah terjadi.\n\nJangan dengarkan lebih dari satu menit.";
const FOTO: &str = "Foto lama yang menempel di tiang gerbang. Dua anak memegang radio mainan.\n\nDi belakangnya, tulisan tangan yang kamu kenal: \"Kak Raka, jangan jawab kalau aku memanggil.\"";

struct Ui<'a> {
    game: &'a mut Game,
    sfx: &'a mut SfxQueue,
}

impl Ui<'_> {
    fn say(&self, text: &str) {
        emit("subtitle", text);
    }

    fn read(&mut self, flag: u32, text: &str) {
        self.game.flags |= flag;
        emit("document", text);
    }
}

fn prompt(kind: Kind, game: &Game) -> &'static str {
    match kind {
        Kind::Log | Kind::Memo => "Baca dokumen",
        Kind::Foto => "Lihat foto",
        Kind::Kunci => "Ambil kunci",
        Kind::Sekering => "Ambil sekering",
        Kind::Baterai => "Ambil baterai",
        Kind::PintuKantor if !game.has(PINTU_KANTOR) && !game.has(KUNCI) => "Terkunci",
        Kind::PintuKantor | Kind::PintuGudang => "Buka pintu",
        Kind::PintuUtara => "Masukkan kode",
        Kind::Radio => "Putar radio",
        Kind::Panel => "Periksa panel listrik",
    }
}

#[allow(clippy::too_many_arguments)]
fn interact(
    controls: Res<Controls>,
    spatial: SpatialQuery,
    eye: Single<&Transform, With<Eye>>,
    player: Single<Entity, With<Player>>,
    targets: Query<&Kind>,
    mut doors: Query<(&Kind, &mut Door)>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    mut noise: ResMut<Noise>,
    mut commands: Commands,
    mut last: Local<String>,
) {
    if !game.playing {
        return;
    }
    let filter = SpatialQueryFilter::from_excluded_entities([*player]);
    let hit = spatial
        .cast_ray(eye.translation, eye.forward(), 2.4, true, &filter)
        .and_then(|h| targets.get(h.entity).ok().map(|k| (h.entity, *k)));
    // Pintu yang sudah terbuka tidak punya prompt
    let hit = hit.filter(|(e, _)| doors.get(*e).map_or(true, |(_, d)| !d.open));

    let text = hit.map_or("", |(_, k)| prompt(k, &game));
    if *last != text {
        emit("prompt", text);
        *last = text.to_string();
    }

    let mut open: Option<Kind> = None;
    for command in &controls.commands {
        let mut ui = Ui {
            game: &mut game,
            sfx: &mut sfx,
        };
        if command == "interact" && !ui.game.paused {
            let Some((entity, kind)) = hit else { continue };
            match kind {
                Kind::Log => ui.read(DOK_LOG, LOG),
                Kind::Memo => ui.read(DOK_MEMO, MEMO),
                Kind::Foto => ui.read(DOK_FOTO, FOTO),
                Kind::Kunci | Kind::Sekering | Kind::Baterai => {
                    match kind {
                        Kind::Kunci => ui.game.flags |= KUNCI,
                        Kind::Sekering => ui.game.flags |= SEKERING,
                        _ => {
                            ui.game.flags |= BATERAI;
                            ui.game.battery = 100.0;
                            ui.say("Baterai senter penuh.");
                        }
                    }
                    ui.sfx.0.push((Sfx::Click, None));
                    commands.entity(entity).despawn();
                }
                Kind::PintuKantor => {
                    if ui.game.has(KUNCI) {
                        ui.game.flags |= PINTU_KANTOR;
                        open = Some(kind);
                    } else {
                        ui.say("Terkunci. Pasti ada kuncinya di sekitar sini.");
                    }
                }
                Kind::PintuGudang => {
                    ui.game.flags |= PINTU_GUDANG;
                    open = Some(kind);
                }
                Kind::Radio => emit("radio", ""),
                Kind::Panel => {
                    if ui.game.has(LISTRIK) {
                        ui.say("Listrik sudah menyala.");
                    } else if ui.game.has(SEKERING) {
                        ui.game.flags |= LISTRIK;
                        ui.sfx.0.push((Sfx::Click, None));
                        ui.say("Lampu darurat menyala. Sesuatu di bawah tanah ikut terbangun.");
                        emit("checkpoint", "");
                    } else {
                        ui.say("Sekeringnya hilang.");
                    }
                }
                Kind::PintuUtara => {
                    if ui.game.has(LISTRIK) {
                        emit("keypad", "");
                    } else {
                        ui.say("Keypad-nya mati. Tidak ada listrik.");
                    }
                }
            }
        } else if let Some(freq) = command.strip_prefix("radio:") {
            ui.sfx.0.push((Sfx::Static, None));
            noise.0.push((eye.translation, 10.0));
            if freq == RADIO_BENAR {
                ui.game.flags |= RADIO;
                ui.sfx.0.push((Sfx::Whisper, None));
                ui.say("\"Kak Raka... pintu utara. Kosong, empat, dua belas. Hari aku hilang.\"");
                emit("checkpoint", "");
            } else {
                ui.say("Hanya desis statis.");
            }
        } else if let Some(code) = command.strip_prefix("code:") {
            if code == KODE_BENAR && ui.game.has(LISTRIK) {
                ui.game.flags |= PINTU_UTARA;
                open = Some(Kind::PintuUtara);
            } else {
                ui.sfx.0.push((Sfx::Knock, Some(Vec3::new(0.0, 1.5, -6.0))));
                noise.0.push((eye.translation, 9.0));
                ui.say("Kode salah. Dari balik pintu, ada yang mengetuk balik.");
            }
        }
    }
    if let Some(wanted) = open {
        for (kind, mut door) in &mut doors {
            if *kind == wanted && !door.open {
                door.open = true;
                sfx.0.push((Sfx::Creak, Some(door.hinge)));
                noise.0.push((door.hinge, 8.0));
                emit("checkpoint", "");
            }
        }
    }
}

fn swing(
    time: Res<Time>,
    mut commands: Commands,
    mut doors: Query<(Entity, &mut Door, &mut Transform)>,
) {
    for (entity, mut door, mut transform) in &mut doors {
        if door.open && door.turned < 1.6 {
            if door.turned == 0.0 {
                commands.entity(entity).remove::<(RigidBody, Collider)>();
            }
            let step = (time.delta_secs() * 1.4).min(1.6 - door.turned);
            door.turned += step;
            transform.rotate_around(door.hinge, Quat::from_rotation_y(step));
        }
    }
}

fn progress(
    mut game: ResMut<Game>,
    player: Single<&Transform, With<Player>>,
    mut last: Local<String>,
    mut shown: Local<i32>,
) {
    if !game.playing {
        return;
    }
    if game.has(PINTU_UTARA) && !game.has(TAMAT) && player.translation.z < -13.0 {
        game.flags |= TAMAT;
        emit("ending", "");
        emit("checkpoint", "");
    }
    let mut items = Vec::new();
    for (flag, name) in [
        (KUNCI, "Kunci kantor"),
        (SEKERING, "Sekering"),
        (DOK_LOG, "Log jaga"),
        (DOK_MEMO, "Memo ARK-09"),
        (DOK_FOTO, "Foto lama"),
    ] {
        let used = flag == SEKERING && game.has(LISTRIK);
        if game.has(flag) && !used {
            items.push(name);
        }
    }
    let status = format!("{}|{}", game.objective(), items.join(", "));
    if *last != status {
        emit("status", &status);
        *last = status;
    }
    let percent = game.battery.ceil() as i32;
    if *shown != percent {
        emit("battery", &percent.to_string());
        *shown = percent;
    }
}

/// Menerima perintah menu, pengaturan, dan menyimpan checkpoint.
fn menu(
    controls: Res<Controls>,
    mut game: ResMut<Game>,
    mut settings: ResMut<Settings>,
    mut player: Single<(&mut Transform, &mut Position, &mut Player)>,
    items: Query<(Entity, &Kind)>,
    mut doors: Query<(&Kind, &mut Door)>,
    mut commands: Commands,
    mut save_next: Local<bool>,
) {
    // Ditunda satu frame agar flag dari sistem lain sudah tercatat
    if *save_next {
        let p = player.0.translation;
        emit(
            "save",
            &format!("{},{:.0},{:.2},{:.2}", game.flags, game.battery, p.x, p.z),
        );
        *save_next = false;
    }
    for command in &controls.commands {
        let (name, value) = command.split_once(':').unwrap_or((command, ""));
        let number: f32 = value.parse().unwrap_or(0.0);
        match name {
            "start" => game.playing = true,
            "pause" => game.paused = number > 0.0,
            "quality" => settings.quality = number as u8,
            "volume" => settings.volume = number,
            "sensitivity" => settings.sensitivity = number,
            "bob" => settings.bob = number,
            "brightness" => settings.brightness = number,
            "save" => *save_next = true,
            "load" => {
                let v: Vec<f32> = value.split(',').filter_map(|s| s.parse().ok()).collect();
                let [flags, battery, x, z] = v[..] else {
                    continue;
                };
                game.flags = flags as u32;
                game.battery = battery;
                let at = Vec3::new(x, SPAWN.y, z);
                player.0.translation = at;
                player.1.0 = at;
                player.2.yaw = 0.0;
                for (entity, kind) in &items {
                    let taken = match kind {
                        Kind::Kunci => game.has(KUNCI),
                        Kind::Sekering => game.has(SEKERING),
                        Kind::Baterai => game.has(BATERAI),
                        _ => false,
                    };
                    if taken {
                        commands.entity(entity).despawn();
                    }
                }
                for (kind, mut door) in &mut doors {
                    door.open = match kind {
                        Kind::PintuKantor => game.has(PINTU_KANTOR),
                        Kind::PintuGudang => game.has(PINTU_GUDANG),
                        Kind::PintuUtara => game.has(PINTU_UTARA),
                        _ => false,
                    };
                }
            }
            _ => {}
        }
    }
}

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (menu, interact, swing, progress).chain());
    }
}
