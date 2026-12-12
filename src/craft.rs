//! Generates/Crafts objects like the player and the different enemy variants.

use std::f32::consts::PI;

use avian2d::prelude::*;
use bevy::prelude::*;
use rand::Rng as _;

use crate::{
    AppState, GameRng,
    assets::GameAssets,
    collision::ColliderShape,
    combat::Combat,
    enemy::{AiBehavior, Direction, EnemyMarker},
    movement::{FixedTransform, RestrictToWindow, Velocity},
    player::{PlayerMarker, PlayerMovementConfig, PlayerWeapon},
    projectiles::ProjectileConfig,
    weapons::{WeaponConfig, attach_weapons},
};

pub(super) fn init_crafts(mut commands: Commands, assets: Res<GameAssets>) {
    commands.insert_resource(Crafts::default_with_assets(&assets));
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), setup)
        .add_systems(OnExit(AppState::Playing), despawn_all_gameplay_entities);
}

#[derive(Component, Clone, Copy)]
pub(crate) struct GameplayEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnemyTypes {
    Asteroid,
    SpaceThing,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum CraftId {
    Dragon,
    Asteroid,
    SpaceThing,
    Rock,
    Fireball,
}

#[derive(Clone)]
pub struct CraftConfig {
    pub sprite: Handle<Image>,
    pub tint: Option<Color>,
    pub rotation: f32,
    pub scale: f32,
    pub colliders: Vec<ColliderShape>,
    pub velocity: Vec2,
    pub _ai: Option<AiBehavior>,
    pub max_health: Option<f32>,
    pub weapons: Vec<WeaponConfig>,
    pub projectile: Option<ProjectileConfig>,
}

impl CraftConfig {
    pub fn to_collider(&self) -> Option<Collider> {
        let parts: Vec<(Position, Rotation, Collider)> = self
            .colliders
            .iter()
            .map(ColliderShape::to_collider_with_pose)
            .collect();

        if parts.is_empty() {
            None
        } else {
            Some(Collider::compound(parts))
        }
    }
}

#[derive(Resource)]
pub struct Crafts {
    pub player: CraftConfig,
    pub _asteroid: CraftConfig,
    pub space_thing: CraftConfig,
    pub rock_projectile: CraftConfig,
    pub fireball: CraftConfig,
}

impl Crafts {
    pub fn default_with_assets(assets: &GameAssets) -> Self {
        Self {
            player: CraftConfig {
                sprite: assets.dragon.clone(),
                tint: Some(Color::srgb(1.0, 0.4, 0.1)),
                rotation: 0.,
                scale: 0.25,
                colliders: vec![
                    ColliderShape::Capsule {
                        radius: 128.,
                        length: 1024.,
                        offset: Vec2::ZERO,
                    },
                    ColliderShape::Circle {
                        radius: 256.,
                        offset: Vec2::new(384., 96.),
                    },
                    ColliderShape::Circle {
                        radius: 256.,
                        offset: Vec2::new(-384., 96.),
                    },
                ],
                velocity: Vec2::ZERO,
                _ai: None,
                max_health: Some(100.),
                weapons: vec![
                    WeaponConfig {
                        offset: Vec2::new(256.0, 256.0),
                        fire_rate: 8.0, // machine-gun rocks
                        projectile: CraftId::Rock,
                        start_active: false,
                        direction: Vec2::new(0., 1.),
                        speed: 10.,
                    },
                    WeaponConfig {
                        offset: Vec2::new(-256.0, 256.0),
                        fire_rate: 8.0, // machine-gun rocks
                        projectile: CraftId::Rock,
                        start_active: false,
                        direction: Vec2::new(0., 1.),
                        speed: 10.,
                    },
                    WeaponConfig {
                        offset: Vec2::new(0.0, 512.0),
                        fire_rate: 2.0, // fireball
                        projectile: CraftId::Fireball,
                        start_active: false,
                        direction: Vec2::new(0., 1.),
                        speed: 3.,
                    },
                ],
                projectile: None,
            },
            _asteroid: CraftConfig {
                sprite: assets.asteroid_medium.clone(),
                tint: None,
                rotation: 0.,
                scale: 0.25,
                colliders: vec![ColliderShape::Circle {
                    radius: 256.,
                    offset: Vec2::ZERO,
                }],
                velocity: Vec2::new(0.0, -1.0),
                _ai: None,
                max_health: Some(10.),
                weapons: vec![],
                projectile: None,
            },
            space_thing: CraftConfig {
                sprite: assets.sonde.clone(),
                tint: None,
                rotation: 0.,
                scale: 0.25,
                colliders: vec![ColliderShape::Circle {
                    radius: 384.,
                    offset: Vec2::ZERO,
                }],
                velocity: Vec2::new(0.0, -1.0),
                _ai: Some(AiBehavior::LeftRight(-200.0, 200.0)),
                max_health: Some(25.),
                weapons: vec![],
                projectile: None,
            },
            rock_projectile: CraftConfig {
                sprite: assets._iceball.clone(),
                tint: None,
                rotation: 0.,
                scale: 0.25,
                colliders: vec![ColliderShape::Circle {
                    radius: 12.,
                    offset: Vec2::ZERO,
                }],
                velocity: Vec2::ZERO,
                _ai: None,
                max_health: None,
                weapons: vec![],
                projectile: Some(ProjectileConfig {
                    lifetime: 1.5,
                    damage: 1.,
                }),
            },
            fireball: CraftConfig {
                sprite: assets.fireball.clone(),
                tint: None,
                rotation: 0.,
                scale: 0.5,
                colliders: vec![ColliderShape::Circle {
                    radius: 24.,
                    offset: Vec2::ZERO,
                }],
                velocity: Vec2::ZERO,
                _ai: None,
                max_health: None,
                weapons: vec![],
                projectile: Some(ProjectileConfig {
                    lifetime: 7.5,
                    damage: 10.,
                }),
            },
        }
    }

    pub fn get(&self, id: CraftId) -> &CraftConfig {
        match id {
            CraftId::Dragon => &self.player,
            CraftId::Asteroid => &self._asteroid,
            CraftId::Rock => &self.rock_projectile,
            CraftId::Fireball => &self.fireball,
            CraftId::SpaceThing => &self.space_thing,
        }
    }

    pub fn get_adapted<F: FnOnce(&mut CraftConfig)>(&self, id: CraftId, adapter: F) -> CraftConfig {
        let mut config = self.get(id).clone();
        adapter(&mut config);
        config
    }
}

pub(crate) fn spawn_from_config(
    commands: &mut Commands,
    config: &CraftConfig,
    pos: Vec2,
    extra: impl Bundle, // PlayerMarker, GameplayEntity, etc.
    extra_weapon: impl Bundle + Clone,
) {
    let mut sprite = Sprite::from_image(config.sprite.clone());
    if let Some(tint) = config.tint {
        sprite.color = tint;
    }
    let transform = Transform::from_xyz(pos.x, pos.y, 0.0)
        .with_scale(Vec3::ONE * config.scale)
        .with_rotation(Quat::from_axis_angle(Vec3::Z, config.rotation));
    let mut entity_commands = commands.spawn((
        sprite,
        transform,
        FixedTransform {
            current: transform,
            previous: transform,
        },
        Velocity::from(config.velocity),
        CollisionEventsEnabled,
        RigidBody::Kinematic,
        Position::from_xy(pos.x, pos.y),
        Rotation::default(),
        LinearVelocity::ZERO,
        extra,
    ));

    if let Some(collider) = config.to_collider() {
        entity_commands.insert(collider);
    }

    if let Some(max_health) = config.max_health {
        entity_commands.insert(Combat {
            health: max_health,
            max_health,
        });
    }

    attach_weapons(&mut entity_commands, &config.weapons, extra_weapon);
}

fn setup(
    mut commands: Commands,
    movement_config: Res<PlayerMovementConfig>,
    mut rng: ResMut<GameRng>,
    assets: Res<GameAssets>,
) {
    spawn_player(&mut commands, movement_config, &assets);
    spawn_enemy(
        EnemyTypes::Asteroid,
        Vec2::new(300., 400.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        EnemyTypes::Asteroid,
        Vec2::new(-150., 500.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        EnemyTypes::Asteroid,
        Vec2::new(0., 600.),
        &mut commands,
        &mut rng,
        &assets,
    );
    spawn_enemy(
        EnemyTypes::SpaceThing,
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
        crafts.get(CraftId::Dragon),
        Vec2::new(0., -400.),
        (
            PlayerMarker,
            RestrictToWindow::horizontal_and_vertical(
                movement_config.horizontal_edge,
                movement_config.vertical_edge,
            ),
            GameplayEntity,
        ),
        (PlayerWeapon, GameplayEntity),
    );
}

fn spawn_enemy(
    kind: EnemyTypes,
    pos: Vec2,
    commands: &mut Commands,
    rng: &mut GameRng,
    assets: &Res<GameAssets>,
) {
    let crafts = Crafts::default_with_assets(assets);
    match kind {
        EnemyTypes::Asteroid => {
            let angle = rng.0.random_range(0.0..2. * PI);
            let config = crafts.get_adapted(CraftId::Asteroid, |config| {
                config.rotation = angle;
            });
            spawn_from_config(commands, &config, pos, (GameplayEntity, EnemyMarker), ());
        }
        EnemyTypes::SpaceThing => {
            spawn_from_config(
                commands,
                crafts.get(CraftId::SpaceThing),
                pos,
                (
                    AiBehavior::LeftRight(-200., 200.),
                    Direction::Left,
                    (GameplayEntity, EnemyMarker),
                ),
                (),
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
