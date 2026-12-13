//! The enemy module implements different ai behaviors of the enemies that face the player.

use bevy::prelude::*;

use crate::{GameSet, PlayingState, movement::Velocity};

const OFFSCREEN_Y: f32 = -900.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        ai_simple_left_right
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::InputAndAi),
    )
    .add_systems(
        Update,
        despawn_offscreen_enemies
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::GameLogic),
    );
}

#[derive(Component, Clone, Copy)]
pub(crate) struct EnemyMarker;

#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub(crate) enum AiBehavior {
    LeftRight(f32, f32),
}

#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Left,
    Right,
}

/// The sprite is animated by changing its translation depending on the time that has passed since
/// the last frame.
pub(super) fn ai_simple_left_right(
    mut sprite_position: Query<(&mut Direction, &mut Velocity, &Transform, &AiBehavior)>,
) {
    for (mut direction, mut velocity, transform, behavior) in &mut sprite_position {
        velocity.x = match *direction {
            Direction::Right => 1.,
            Direction::Left => -1.,
        };

        let AiBehavior::LeftRight(min_x, max_x) = *behavior;
        if transform.translation.x < min_x {
            *direction = Direction::Right;
        } else if transform.translation.x > max_x {
            *direction = Direction::Left;
        }
    }
}

fn despawn_offscreen_enemies(
    mut commands: Commands,
    enemies: Query<(Entity, &Transform), With<EnemyMarker>>,
) {
    for (entity, transform) in &enemies {
        if transform.translation.y <= OFFSCREEN_Y {
            commands.entity(entity).despawn();
        }
    }
}
