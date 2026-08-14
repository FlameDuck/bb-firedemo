use bevy::audio::AudioSource;
use bevy::prelude::*;
use std::sync::Arc;

const FIRE_BYTES: &[u8] = include_bytes!("../fire.ogg");

#[derive(Component)]
pub struct MusicChannel;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, play_music);
    }
}

fn play_music(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let handle = sources.add(AudioSource { bytes: Arc::from(FIRE_BYTES) });
    commands.spawn((AudioPlayer(handle), PlaybackSettings::LOOP, MusicChannel));
}
