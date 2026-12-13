//! Contains components and systems that generate collision shapes and collision events.
use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    GameSet,
    collision::ColliderKind::{Other, PlayerProjectile},
    combat::DamageEvent,
    enemy::EnemyMarker,
    player::PlayerMarker,
    projectiles::{Projectile, ProjectileTypes},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, player_hit_enemy.in_set(GameSet::Collision));
}

#[derive(Clone)]
pub enum ColliderShape {
    Circle {
        radius: f32,
        offset: Vec2,
    },
    #[expect(unused, reason = "In dev")]
    Aabb {
        half_extents: Vec2,
        offset: Vec2,
    },
    Capsule {
        radius: f32,
        length: f32,
        offset: Vec2,
    },
}

impl ColliderShape {
    pub(crate) fn to_collider_with_pose(&self) -> (Position, Rotation, Collider) {
        match self {
            ColliderShape::Circle { radius, offset } => (
                Position::from_xy(offset.x, offset.y),
                Rotation::default(),
                Collider::circle(*radius),
            ),
            ColliderShape::Aabb {
                half_extents,
                offset,
            } => (
                Position::from_xy(offset.x, offset.y),
                Rotation::default(),
                Collider::rectangle(half_extents.x * 2.0, half_extents.y * 2.0),
            ),
            ColliderShape::Capsule {
                radius,
                length,
                offset,
            } => (
                Position::from_xy(offset.x, offset.y),
                Rotation::default(),
                Collider::capsule(*radius, *length),
            ),
        }
    }
}

#[expect(unused, reason = "In dev")]
#[derive(Debug, Clone, Copy, PartialEq)]
enum ColliderKind {
    Player(Entity),
    Enemy(Entity),
    PlayerProjectile(Entity, f32, ProjectileTypes),
    EnemyProjectile(Entity, f32),
    Other(Entity),
}

fn classify(
    entity: Entity,
    players: &Query<(), With<PlayerMarker>>,
    enemies: &Query<(), With<EnemyMarker>>,
    projectiles: &Query<&Projectile>,
) -> ColliderKind {
    if players.contains(entity) {
        ColliderKind::Player(entity)
    } else if enemies.contains(entity) {
        ColliderKind::Enemy(entity)
    } else if let Ok(proj) = projectiles.get(entity) {
        PlayerProjectile(entity, proj.damage, proj.kind)
    } else {
        Other(entity)
    }
}

fn player_hit_enemy(
    mut collisions: MessageReader<CollisionStart>,
    players: Query<(), With<PlayerMarker>>,
    enemies: Query<(), With<EnemyMarker>>,
    projectiles: Query<&Projectile>,
    mut damage_events: MessageWriter<DamageEvent>,
    mut commands: Commands,
) {
    for event in collisions.read() {
        let a = event.collider1;
        let b = event.collider2;
        let kind_a = classify(a, &players, &enemies, &projectiles);
        let kind_b = classify(b, &players, &enemies, &projectiles);

        match (kind_a, kind_b) {
            // projectiles hit enemies
            (ColliderKind::Enemy(enemy), ColliderKind::PlayerProjectile(projectile, dmg, kind))
            | (ColliderKind::PlayerProjectile(projectile, dmg, kind), ColliderKind::Enemy(enemy)) =>
            {
                damage_events.write(DamageEvent {
                    target: enemy,
                    amount: dmg,
                    source: projectile,
                    projectile: Some(kind),
                });
                commands.entity(projectile).despawn();
            }

            // player enemy collision
            (ColliderKind::Enemy(enemy), ColliderKind::Player(player))
            | (ColliderKind::Player(player), ColliderKind::Enemy(enemy)) => {
                damage_events.write(DamageEvent {
                    target: enemy,
                    amount: 20.,
                    source: player,
                    projectile: None,
                });
                damage_events.write(DamageEvent {
                    target: player,
                    amount: 50.,
                    source: enemy,
                    projectile: None,
                });
            }

            // projectiles of enemies hit player:
            (ColliderKind::Player(_player), ColliderKind::EnemyProjectile(_projectile, _dmg))
            | (ColliderKind::EnemyProjectile(_projectile, _dmg), ColliderKind::Player(_player)) => {
                todo!("No enemy projectiles yet");
            }

            // We don't do anything for those kind collisions:
            (ColliderKind::Other(_), _)
            | (_, ColliderKind::Other(_))
            | (ColliderKind::Player(_), ColliderKind::Player(_))
            | (ColliderKind::Enemy(_), ColliderKind::Enemy(_))
            | (ColliderKind::PlayerProjectile(_, _, _), ColliderKind::PlayerProjectile(_, _, _))
            | (ColliderKind::EnemyProjectile(_, _), ColliderKind::EnemyProjectile(_, _))
            | (ColliderKind::PlayerProjectile(_, _, _), ColliderKind::Player(_))
            | (ColliderKind::Player(_), ColliderKind::PlayerProjectile(_, _, _))
            | (ColliderKind::EnemyProjectile(_, _), ColliderKind::Enemy(_))
            | (ColliderKind::Enemy(_), ColliderKind::EnemyProjectile(_, _))
            | (ColliderKind::EnemyProjectile(_, _), ColliderKind::PlayerProjectile(_, _, _))
            | (ColliderKind::PlayerProjectile(_, _, _), ColliderKind::EnemyProjectile(_, _)) => {
                // do nothing
            }
        }
    }
}
