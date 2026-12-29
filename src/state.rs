//! Status permainan, pengaturan, dan antrean perintah antar sistem.
use bevy::prelude::*;

pub const KUNCI: u32 = 1;
pub const SEKERING: u32 = 2;
pub const LISTRIK: u32 = 4;
pub const PINTU_KANTOR: u32 = 8;
pub const RADIO: u32 = 16;
pub const TAMAT: u32 = 32;
pub const DOK_LOG: u32 = 64;
pub const DOK_MEMO: u32 = 128;
pub const DOK_FOTO: u32 = 256;
pub const BATERAI: u32 = 512;
pub const PINTU_GUDANG: u32 = 1024;
pub const PINTU_UTARA: u32 = 2048;

#[derive(Resource)]
pub struct Game {
    pub flags: u32,
    pub battery: f32,
    pub playing: bool,
    pub paused: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            flags: 0,
            battery: 100.0,
            playing: false,
            paused: false,
        }
    }
}

impl Game {
    pub fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }

    pub fn active(&self) -> bool {
        self.playing && !self.paused
    }

    pub fn objective(&self) -> &'static str {
        if self.has(TAMAT) {
            "Chapter 1 selesai"
        } else if !self.has(KUNCI) && !self.has(PINTU_KANTOR) {
            "Masuk ke lobby dan cari cara membuka kantor"
        } else if !self.has(PINTU_KANTOR) {
            "Buka kantor keamanan di sisi barat"
        } else if !self.has(RADIO) {
            "Temukan frekuensi radio yang benar"
        } else if !self.has(SEKERING) && !self.has(LISTRIK) {
            "Cari sekering di gudang"
        } else if !self.has(LISTRIK) {
            "Pulihkan listrik di panel lobby"
        } else {
            "Buka pintu utara dengan kode"
        }
    }
}

#[derive(Resource)]
pub struct Settings {
    pub quality: u8,
    pub volume: f32,
    pub sensitivity: f32,
    pub bob: f32,
    pub brightness: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            quality: 1,
            volume: 0.8,
            sensitivity: 1.0,
            bob: 1.0,
            brightness: 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sfx {
    Step,
    Creak,
    Click,
    Static,
    Whisper,
    Knock,
    Growl,
    Heart,
}

/// Suara yang diminta sistem lain. `None` berarti tidak berarah.
#[derive(Resource, Default)]
pub struct SfxQueue(pub Vec<(Sfx, Option<Vec3>)>);

/// Suara yang bisa didengar monster: posisi dan jangkauan (meter).
#[derive(Resource, Default)]
pub struct Noise(pub Vec<(Vec3, f32)>);

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>()
            .init_resource::<Settings>()
            .init_resource::<SfxQueue>()
            .init_resource::<Noise>();
    }
}
