//! Contains components and systems that generate collision shapes and collision events.
use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{AppState, GameSet, PlayingState, player::PlayerMarker};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, player_hit_enemy.in_set(GameSet::Collision));
}

fn player_hit_enemy(
    mut collisions: MessageReader<CollisionStart>,
    players: Query<(), With<PlayerMarker>>,
    enemies: Query<(), Without<PlayerMarker>>,
    mut next_state: ResMut<NextState<PlayingState>>,
) {
    for event in collisions.read() {
        let a = event.collider1;
        let b = event.collider2;

        let player_hit = (players.contains(a) && enemies.contains(b))
            || (players.contains(b) && enemies.contains(a));

        if player_hit {
            // trigger game over
            next_state.set(PlayingState::GameOver);
            break;
        }
    }
}
