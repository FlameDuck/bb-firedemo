mod audio;
mod demo;

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "BlitzBasic Firedemo".into(),
                canvas: Some("#demo".into()),
                resolution: (demo::WIDTH, demo::HEIGHT).into(),
                resizable: false,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, spawn_camera)
        .add_plugins((demo::DemoPlugin, audio::MusicPlugin))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
