//! Jembatan Rust <-> JavaScript. Semua input dan HUD lewat sini.
use std::cell::RefCell;

use bevy::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Inbox {
    move_x: f32,
    move_y: f32,
    look_x: f32,
    look_y: f32,
    sprint: bool,
    commands: Vec<String>,
}

thread_local! {
    static INBOX: RefCell<Inbox> = RefCell::new(Inbox::default());
}

#[wasm_bindgen]
pub fn set_move(x: f32, y: f32, sprint: bool) {
    INBOX.with_borrow_mut(|i| {
        i.move_x = x;
        i.move_y = y;
        i.sprint = sprint;
    });
}

#[wasm_bindgen]
pub fn add_look(x: f32, y: f32) {
    INBOX.with_borrow_mut(|i| {
        i.look_x += x;
        i.look_y += y;
    });
}

#[wasm_bindgen]
pub fn command(text: String) {
    INBOX.with_borrow_mut(|i| i.commands.push(text));
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = gameEvent)]
    pub fn emit(kind: &str, data: &str);
}

#[derive(Resource, Default)]
pub struct Controls {
    pub movement: Vec2,
    pub look: Vec2,
    pub sprint: bool,
    pub commands: Vec<String>,
}

fn read_inbox(mut controls: ResMut<Controls>) {
    INBOX.with_borrow_mut(|i| {
        controls.movement = Vec2::new(i.move_x, i.move_y).clamp_length_max(1.0);
        controls.look = Vec2::new(i.look_x, i.look_y);
        controls.sprint = i.sprint;
        controls.commands = std::mem::take(&mut i.commands);
        i.look_x = 0.0;
        i.look_y = 0.0;
    });
}

pub struct BridgePlugin;

impl Plugin for BridgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_systems(PreUpdate, read_inbox);
    }
}
