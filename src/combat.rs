//! Contains the combat rule systems, it mainly reacts on collision events and concludes the game logic.

use bevy::{audio::Volume, prelude::*};

use crate::{
    GameSet, PlayingState,
    assets::GameAssets,
    audio::{VOL_EXPLOSION, VOL_IMPACT_FIRE, VOL_IMPACT_ROCK, oneshot},
    craft::GameplayEntity,
    enemy::EnemyMarker,
    player::PlayerMarker,
    projectiles::ProjectileTypes,
    wave::{WavePlayback, Waves},
};

const PLAYER_DEATH_DURATION: f32 = 3.0;
const PLAYER_DEATH_HEAVY_COUNT: u32 = 5;
const PLAYER_DEATH_LIGHT_GAP: f32 = 0.15;

pub(super) fn plugin(app: &mut App) {
    app.add_message::<DamageEvent>()
        .add_message::<EntityKilled>()
        .add_systems(
            FixedUpdate,
            (
                play_impact_sounds,
                apply_damage,
                play_explosion_sounds,
                victory_or_lost,
            )
                .chain()
                .run_if(in_state(PlayingState::Normal))
                .in_set(GameSet::GameLogic),
        )
        .add_systems(
            Update,
            tick_delayed_explosions
                .run_if(in_state(PlayingState::Normal).or_else(in_state(PlayingState::GameOver))),
        )
        .add_systems(OnExit(PlayingState::GameOver), despawn_delayed_explosions);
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

#[derive(Message)]
pub(crate) struct EntityKilled {
    #[expect(unused, reason = "available for score and VFX")]
    pub(crate) entity: Entity,
    pub(crate) is_player: bool,
}

#[derive(Component)]
struct DelayedExplosion {
    remaining: f32,
    source: Handle<AudioSource>,
    volume: Volume,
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
    players: Query<(), With<PlayerMarker>>,
    mut killed: MessageWriter<EntityKilled>,
    mut commands: Commands,
) {
    for event in damage_events.read() {
        let Ok(mut combat) = combat_query.get_mut(event.target) else {
            continue;
        };
        if combat.health <= 0.0 {
            continue;
        }

        combat.health -= event.amount;

        if combat.health <= 0.0 {
            killed.write(EntityKilled {
                entity: event.target,
                is_player: players.contains(event.target),
            });
            commands.entity(event.target).despawn();
        }
    }
}

fn play_explosion_sounds(
    mut killed: MessageReader<EntityKilled>,
    mut commands: Commands,
    assets: Res<GameAssets>,
) {
    for event in killed.read() {
        if event.is_player {
            let heavy = assets.snd_explosion_heavy.clone();
            let light = assets.snd_explosion_light.clone();
            let heavy_gap = PLAYER_DEATH_DURATION / (PLAYER_DEATH_HEAVY_COUNT - 1) as f32;
            for i in 0..PLAYER_DEATH_HEAVY_COUNT {
                spawn_explosion(
                    &mut commands,
                    heavy.clone(),
                    VOL_EXPLOSION,
                    i as f32 * heavy_gap,
                );
            }
            let light_count = (PLAYER_DEATH_DURATION / PLAYER_DEATH_LIGHT_GAP).round() as u32;
            for i in 0..=light_count {
                spawn_explosion(
                    &mut commands,
                    light.clone(),
                    VOL_EXPLOSION,
                    i as f32 * PLAYER_DEATH_LIGHT_GAP,
                );
            }
        } else {
            spawn_explosion(
                &mut commands,
                assets.snd_explosion_light.clone(),
                VOL_EXPLOSION,
                0.0,
            );
        }
    }
}

fn spawn_explosion(
    commands: &mut Commands,
    source: Handle<AudioSource>,
    volume: Volume,
    delay: f32,
) {
    if delay <= 0.0 {
        commands.spawn((oneshot(source, volume), GameplayEntity));
    } else {
        commands.spawn((
            DelayedExplosion {
                remaining: delay,
                source,
                volume,
            },
            GameplayEntity,
        ));
    }
}

fn tick_delayed_explosions(
    time: Res<Time>,
    delayed: Query<(Entity, &mut DelayedExplosion)>,
    mut commands: Commands,
) {
    for (entity, mut delayed) in delayed {
        delayed.remaining -= time.delta_secs();
        if delayed.remaining <= 0.0 {
            commands.spawn((
                oneshot(delayed.source.clone(), delayed.volume),
                GameplayEntity,
            ));
            commands.entity(entity).despawn();
        }
    }
}

fn despawn_delayed_explosions(
    mut commands: Commands,
    delayed: Query<Entity, With<DelayedExplosion>>,
) {
    for entity in delayed {
        commands.entity(entity).despawn();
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
