//! Generates/Crafts objects like the player and the different enemy variants.

use std::f32::consts::PI;

use avian2d::prelude::*;
use bevy::prelude::*;
use rand::Rng as _;

use crate::{
    AppState, GameRng,
    assets::GameAssets,
    enemy::{AiBehavior, Direction},
    movement::{FixedTransform, RestrictToWindow, Velocity},
    player::{PlayerMarker, PlayerMovementConfig},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), setup)
        .add_systems(OnExit(AppState::Playing), despawn_all_gameplay_entities);
}

#[derive(Component)]
pub(crate) struct GameplayEntity;

enum NonPlayerEntities {
    Asteroid,
    SpaceThing,
}

#[derive(Clone)]
pub struct CraftConfig {
    pub sprite: Handle<Image>,
    pub tint: Option<Color>,
    pub scale: f32,
    pub collider_radius: f32, // later a lost of enums of shapes
    pub velocity: Vec2,
    pub _ai: Option<AiBehavior>,
    // later: health, weapon offsets, etc.
}

pub struct Crafts {
    pub player: CraftConfig,
    pub _asteroid: CraftConfig,
    pub space_thing: CraftConfig,
}

impl Crafts {
    pub fn default_with_assets(assets: &GameAssets) -> Self {
        Self {
            player: CraftConfig {
                sprite: assets.dragon.clone(),
                tint: Some(Color::srgb(1.0, 0.4, 0.1)),
                scale: 0.25,
                collider_radius: 128.0,
                velocity: Vec2::ZERO,
                _ai: None,
            },
            _asteroid: CraftConfig {
                sprite: assets.asteroid_medium.clone(),
                tint: None,
                scale: 0.25,
                collider_radius: 24.0,
                velocity: Vec2::new(0.0, -1.0),
                _ai: None,
            },
            space_thing: CraftConfig {
                sprite: assets.sonde.clone(),
                tint: None,
                scale: 0.25,
                collider_radius: 256.0,
                velocity: Vec2::new(0.0, -1.0),
                _ai: Some(AiBehavior::LeftRight(-200.0, 200.0)),
            },
        }
    }
}

fn spawn_from_config(
    commands: &mut Commands,
    config: &CraftConfig,
    pos: Vec2,
    extra: impl Bundle, // PlayerMarker, GameplayEntity, etc.
) {
    let mut sprite = Sprite::from_image(config.sprite.clone());
    if let Some(tint) = config.tint {
        sprite.color = tint;
    }
    let transform = Transform::from_xyz(pos.x, pos.y, 0.0).with_scale(Vec3::ONE * config.scale);
    commands.spawn((
        sprite,
        transform,
        FixedTransform {
            current: transform,
            previous: transform,
        },
        Velocity::from(config.velocity),
        Collider::circle(config.collider_radius),
        CollisionEventsEnabled,
        RigidBody::Kinematic,
        Position::from_xy(pos.x, pos.y),
        Rotation::default(),
        LinearVelocity::ZERO,
        extra,
    ));
}

fn setup(
    mut commands: Commands,
    movement_config: Res<PlayerMovementConfig>,
    mut rng: ResMut<GameRng>,
    assets: Res<GameAssets>,
) {
    spawn_player(&mut commands, movement_config, &assets);
    spawn_enemy(
        NonPlayerEntities::Asteroid,
        Vec2::new(300., 400.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        NonPlayerEntities::Asteroid,
        Vec2::new(-150., 500.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        NonPlayerEntities::Asteroid,
        Vec2::new(0., 600.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        NonPlayerEntities::SpaceThing,
        Vec2::new(0., 800.),
        &mut commands,
        &mut rng,
        &assets,
    );

    //commands.spawn(AudioPlayer::new(assets.story.clone()));
}

fn spawn_player(
    commands: &mut Commands,
    movement_config: Res<PlayerMovementConfig>,
    assets: &Res<GameAssets>,
) {
    let crafts = Crafts::default_with_assets(assets);

    let mut sprite = Sprite::from_image(assets.dragon.clone());
    sprite.color = Color::srgb(1.0, 0.4, 0.1);

    spawn_from_config(
        commands,
        &crafts.player,
        Vec2::new(0., -400.),
        (
            PlayerMarker,
            RestrictToWindow::horizontal_and_vertical(
                movement_config.horizontal_edge,
                movement_config.vertical_edge,
            ),
            GameplayEntity,
        ),
    );
}

fn spawn_enemy(
    kind: NonPlayerEntities,
    pos: Vec2,
    commands: &mut Commands,
    rng: &mut GameRng,
    assets: &Res<GameAssets>,
) {
    let crafts = Crafts::default_with_assets(assets);
    match kind {
        NonPlayerEntities::Asteroid => {
            let angle = rng.0.random_range(0.0..2. * PI);
            commands.spawn((
                Sprite::from_image(assets.asteroid_medium.clone()),
                Transform::from_xyz(pos.x, pos.y, 0.)
                    .with_scale(Vec3::ONE * 0.25)
                    .with_rotation(Quat::from_axis_angle(Vec3::Z, angle)),
                Velocity::from(Vec2::new(0.0, -1.)),
                GameplayEntity,
            ));
        }
        NonPlayerEntities::SpaceThing => {
            spawn_from_config(
                commands,
                &crafts.space_thing,
                pos,
                (
                    AiBehavior::LeftRight(-200., 200.),
                    Direction::Left,
                    GameplayEntity,
                ),
            );
        }
    }
}

fn despawn_all_gameplay_entities(
    mut commands: Commands,
    gameplay: Query<Entity, With<GameplayEntity>>,
) {
    // Despawn every gameplay entity
    for entity in &gameplay {
        commands.entity(entity).despawn();
    }
}
