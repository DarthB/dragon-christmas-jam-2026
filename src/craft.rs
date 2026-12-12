//! Generates/Crafts objects like the player and the different enemy variants.

use std::{f32::consts::PI};

use ::bevy::prelude::*;
use rand::Rng as _;

use crate::{
    GameRng, assets::GameAssets, enemy::{AiBehavior, Direction}, movement::{RestrictToWindow, Velocity}, player::{PlayerMarker, PlayerMovementConfig},
};

enum NonPlayerEntities {
    Asteroid,
    SpaceThing,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, setup);
}

fn setup(
    mut commands: Commands,
    movement_config: Res<PlayerMovementConfig>,
    mut rng: ResMut<GameRng>,
    assets: Res<GameAssets>,
) {
    commands.spawn(Camera2d);

    spawn_player(&mut commands, movement_config, &assets);
    spawn_enemy( NonPlayerEntities::Asteroid, Vec2::new(300., 400.), &mut commands, &mut rng, &assets);
    spawn_enemy( NonPlayerEntities::Asteroid, Vec2::new(-150., 500.), &mut commands, &mut rng, &assets);
    spawn_enemy( NonPlayerEntities::Asteroid, Vec2::new(0., 600.), &mut commands, &mut rng, &assets);
    spawn_enemy( NonPlayerEntities::SpaceThing, Vec2::new(0., 800.), &mut commands, &mut rng, &assets);
    
    commands.spawn(AudioPlayer::new(assets.story.clone()));
}

fn spawn_player(
    commands: &mut Commands,
    movement_config: Res<PlayerMovementConfig>,
    assets: &Res<GameAssets>,
) {
    let mut sprite = Sprite::from_image(assets.dragon.clone());
    sprite.color = Color::srgb(1.0, 0.4, 0.1);

    commands.spawn((
        sprite,
        Transform::from_xyz(0., -400., 0.).with_scale(Vec3::ONE * 0.25),
        PlayerMarker,
        Velocity::from(Vec2::ZERO),
        RestrictToWindow::horizontal_and_vertical(
            movement_config.horizontal_edge,
            movement_config.vertical_edge,
        ),
    ));
}

fn spawn_enemy(kind: NonPlayerEntities, pos: Vec2, commands: &mut Commands, rng: &mut GameRng, assets: &Res<GameAssets>) {
    match kind {
        NonPlayerEntities::Asteroid => {
            let angle = rng.0.random_range(0.0..2.*PI);
            commands.spawn((
                Sprite::from_image(assets.asteroid_medium.clone()),
                Transform::from_xyz(pos.x, pos.y, 0.).with_scale(Vec3::ONE * 0.25).with_rotation(Quat::from_axis_angle(Vec3::Z, angle)),
                Velocity::from(Vec2::new(0.0, -1.)),
            ));
        }
        NonPlayerEntities::SpaceThing => {
            commands.spawn((
                Sprite::from_image(assets.sonde.clone()),
                Transform::from_xyz(pos.x, pos.y, 0.).with_scale(Vec3::ONE * 0.25),
                Velocity::from(Vec2::new(0.0, -1.)),
                AiBehavior::LeftRight(-200., 200.),
                Direction::Left
            ));

        },
    }
}
