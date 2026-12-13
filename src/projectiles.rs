//! Lifetime management of projectiles and adding effects for projectiles

use bevy::prelude::*;

use crate::{GameSet, PlayingState, craft::CraftId};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        FixedPreUpdate,
        update_projectiles
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::InputAndAi),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectileTypes {
    Rock,
    Fire,
}

impl TryFrom<CraftId> for ProjectileTypes {
    type Error = String;

    fn try_from(value: CraftId) -> std::prelude::v1::Result<Self, Self::Error> {
        Ok(match value {
            CraftId::Rock => ProjectileTypes::Rock,
            CraftId::Fireball => ProjectileTypes::Fire,
            CraftId::Asteroid | CraftId::SpaceThing | CraftId::Dragon => {
                return Err("not a projectile".to_owned());
            }
        })
    }
}

#[derive(Clone)]
pub struct ProjectileConfig {
    pub lifetime: f32,
    pub damage: f32,
    // later: on-hit effects, pierce, etc.
}

#[derive(Component)]
pub struct Projectile {
    pub lifetime: f32,
    pub damage: f32,
    #[expect(unused, reason = "In dev")]
    pub kind: ProjectileTypes,
}

fn update_projectiles(
    projectiles: Query<(Entity, &mut Projectile)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (entity, mut projectile) in projectiles {
        projectile.lifetime -= time.delta_secs();
        if projectile.lifetime < 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
