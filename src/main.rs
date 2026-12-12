use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::assets::load_assets;

use rand::rngs::StdRng;
use rand::SeedableRng;


mod assets;
mod collision;
mod combat;
mod craft;
mod enemy;
mod movement;
mod player;
mod projectiles;
mod wave;
mod weapons;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum GameSet {
    InputAndAi,
    Movement,
    Collision,
    GameLogic,
}

#[derive(Resource)]
pub(crate) struct GameRng(StdRng);

fn main() {
    App::new()
    .insert_resource(GameRng(StdRng::from_os_rng()))
        .configure_sets(
            Update,
            (
                GameSet::InputAndAi,
                GameSet::Movement,
                GameSet::Collision,
                GameSet::GameLogic,
            )
                .chain(),
        )
        .add_plugins((
            DefaultPlugins,
            craft::plugin,
            player::plugin,
            movement::plugin,
            enemy::plugin,
        ))
        .add_systems(PreStartup, (load_assets, hide_cursor).chain())
        .run();
}

fn hide_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}
