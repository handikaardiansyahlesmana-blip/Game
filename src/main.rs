mod audio;
mod bridge;
mod decor;
mod events;
mod interaction;
mod level;
mod monster;
mod nav;
mod player;
mod state;

use avian3d::prelude::*;
use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }),
        PhysicsPlugins::default(),
    ))
    .insert_resource(ClearColor(Color::srgb(0.015, 0.02, 0.028)))
    .add_plugins((
        state::StatePlugin,
        bridge::BridgePlugin,
        level::LevelPlugin,
        player::PlayerPlugin,
        interaction::InteractionPlugin,
        events::EventsPlugin,
        audio::AudioPlugin,
        monster::MonsterPlugin,
    ))
    .run();
}
