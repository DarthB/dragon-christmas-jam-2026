//! Contains the global list of game assets and registers it as a resource.
use bevy::prelude::*;

#[derive(Resource)]
pub(crate) struct GameAssets {
    // Player
    pub(crate) dragon: Handle<Image>,

    // Projectiles
    pub(crate) fireball: Handle<Image>,
    pub(crate) _iceball: Handle<Image>,

    // Debris
    pub(crate) _asteroid_small: Handle<Image>,
    pub(crate) asteroid_medium: Handle<Image>,

    // Enemies
    pub(crate) sonde: Handle<Image>,

    // Sounds
    pub(crate) _story: Handle<AudioSource>,
}

pub(super) fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameAssets {
        dragon: asset_server.load("dragon.png"),
        fireball: asset_server.load("projectiles/fireball.png"),
        _iceball: asset_server.load("projectiles/iceball.png"),
        _asteroid_small: asset_server.load("debris/debris-1.png"),
        asteroid_medium: asset_server.load("debris/debris-2.png"),
        sonde: asset_server.load("enemies/sonde.png"),
        _story: asset_server.load("story/dragon_intro.mp3"),
    });
}
