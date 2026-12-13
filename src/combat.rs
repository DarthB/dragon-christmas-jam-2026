//! Contains the combat rule systems, it mainly reacts on collision events and concludes the game logic.

use bevy::prelude::*;

use crate::{
    GameSet, PlayingState,
    assets::GameAssets,
    audio::{VOL_IMPACT_FIRE, VOL_IMPACT_ROCK, oneshot},
    craft::GameplayEntity,
    enemy::EnemyMarker,
    player::PlayerMarker,
    projectiles::ProjectileTypes,
    wave::{WavePlayback, Waves},
};

pub(super) fn plugin(app: &mut App) {
    app.add_message::<DamageEvent>().add_systems(
        FixedUpdate,
        (play_impact_sounds, apply_damage, victory_or_lost)
            .chain()
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::GameLogic),
    );
}

#[derive(Component, Debug, Copy, Clone, PartialEq)]
pub(crate) struct Combat {
    pub(crate) health: f32,
    pub(crate) max_health: f32,
}
#[derive(Message)]
pub(crate) struct DamageEvent {
    pub(crate) target: Entity,
    pub(crate) amount: f32,
    #[expect(unused, reason = "In dev")]
    pub(crate) source: Entity,
    pub(crate) projectile: Option<ProjectileTypes>,
}

fn play_impact_sounds(
    mut damage_events: MessageReader<DamageEvent>,
    mut commands: Commands,
    assets: Res<GameAssets>,
) {
    for event in damage_events.read() {
        let Some(kind) = event.projectile else {
            continue;
        };
        let (handle, volume) = match kind {
            ProjectileTypes::Rock => (assets.snd_impact_rock.clone(), VOL_IMPACT_ROCK),
            ProjectileTypes::Fire => (assets.snd_impact_fireball.clone(), VOL_IMPACT_FIRE),
        };
        commands.spawn((oneshot(handle, volume), GameplayEntity));
    }
}

fn apply_damage(
    mut damage_events: MessageReader<DamageEvent>,
    mut combat_query: Query<&mut Combat>,
    mut commands: Commands,
    // ... assets for explosion sound, etc.
) {
    for event in damage_events.read() {
        let Ok(mut combat) = combat_query.get_mut(event.target) else {
            continue;
        };

        combat.health -= event.amount;

        if combat.health <= 0.0 {
            // spawn explosion sound, particles, score, etc.
            // despawn or mark for death
            commands.entity(event.target).despawn();
        }
    }
}

fn victory_or_lost(
    player: Query<(), With<PlayerMarker>>,
    enemies: Query<(), With<EnemyMarker>>,
    playback: Res<WavePlayback>,
    waves: Res<Waves>,
    mut next_state: ResMut<NextState<PlayingState>>,
) {
    if player.is_empty() {
        next_state.set(PlayingState::GameOver);
    } else if playback.campaign_complete(&waves) && enemies.is_empty() {
        next_state.set(PlayingState::Won);
    }
}
