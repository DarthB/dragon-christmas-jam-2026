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

    // Backgrounds
    pub(crate) background: Handle<Image>,
    pub(crate) nebula: Handle<Image>,


    // Sounds
    pub(crate) snd_fireball: Handle<AudioSource>,
    pub(crate) snd_explosion_heavy: Handle<AudioSource>,
    pub(crate) snd_explosion_light: Handle<AudioSource>,
    pub(crate) snd_rock_mg: Handle<AudioSource>,
    pub(crate) snd_impact_fireball: Handle<AudioSource>,
    pub(crate) snd_impact_rock: Handle<AudioSource>,

    // Dialogs
    pub(crate) story: Handle<AudioSource>,
}

pub(super) fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameAssets {
        dragon: asset_server.load("dragon.png"),
        fireball: asset_server.load("projectiles/fireball.png"),
        _iceball: asset_server.load("projectiles/iceball.png"),
        _asteroid_small: asset_server.load("debris/debris-1.png"),
        asteroid_medium: asset_server.load("debris/debris-2.png"),
        sonde: asset_server.load("enemies/sonde.png"),
        background: asset_server.load("background/background_space.jpg"),
        nebula: asset_server.load("background/background_nebula.jpg"),

        snd_fireball: asset_server.load("sounds/dragon_fireball_roar.ogg"),
        snd_explosion_heavy: asset_server.load("sounds/explosion_heavy.ogg"),
        snd_explosion_light: asset_server.load("sounds/explosion_light.ogg"),
        snd_rock_mg: asset_server.load("sounds/rock_mg.ogg"),
        snd_impact_fireball: asset_server.load("sounds/fireball_impact.ogg"),
        snd_impact_rock: asset_server.load("sounds/rock_impact.ogg"),
        story: asset_server.load("story/dragon_intro.mp3"),
    });
}
