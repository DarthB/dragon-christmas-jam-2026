//! The player module contains the input processing of the player and details like score, money and name.
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use crate::{
    GameSet, PlayingState,
    assets::GameAssets,
    audio::{VOL_MG_LOOP, looping},
    craft::CraftId,
    movement::Velocity,
    weapons::Weapon,
};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PlayerMovementConfig>()
        .init_resource::<MouseAccum>()
        .add_systems(
            Update,
            (player_input, accumulate_mouse)
                .run_if(in_state(PlayingState::Normal))
                .in_set(GameSet::InputAndAi),
        )
        .add_systems(
            FixedUpdate,
            mouse_input_to_velocity
                .run_if(in_state(PlayingState::Normal))
                .in_set(GameSet::InputAndAi),
        );
}

#[derive(Component, Clone, Copy)]
pub(crate) struct PlayerMarker;

#[derive(Component, Clone, Copy)]
pub(crate) struct PlayerWeapon;

#[derive(Component)]
struct RockMgLoop;

#[derive(Resource, Default)]
struct MouseAccum(Vec2);

#[derive(Resource)]
pub(crate) struct PlayerMovementConfig {
    sensitivity: f32,
    max_speed: f32,
    acceleration: f32, // higher = snappier response
    deceleration: f32, // higher = stops faster
    pub horizontal_edge: f32,
    pub vertical_edge: f32,
}

impl Default for PlayerMovementConfig {
    fn default() -> Self {
        Self {
            sensitivity: 3. * 3600.0,
            max_speed: 10.0,
            acceleration: 3.0,
            deceleration: 4.0,
            horizontal_edge: 64.,
            vertical_edge: 128.,
        }
    }
}

fn player_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut weapon_query: Query<&mut Weapon, With<PlayerWeapon>>,
    player: Query<Entity, With<PlayerMarker>>,
    mg_loop: Query<Entity, With<RockMgLoop>>,
    mut commands: Commands,
    assets: Res<GameAssets>,
) {
    let active_weapons = keys.pressed(KeyCode::Space) || mouse.pressed(MouseButton::Left);
    let mut has_rock = false;
    for mut weapon in &mut weapon_query {
        weapon.active = active_weapons;
        has_rock |= weapon.config.projectile == CraftId::Rock;
    }

    let should_play = active_weapons && has_rock;
    match (should_play, mg_loop.single()) {
        (true, Err(_)) => {
            let Ok(player) = player.single() else {
                return;
            };
            commands.entity(player).with_children(|parent| {
                parent.spawn((looping(assets.snd_rock_mg.clone(), VOL_MG_LOOP), RockMgLoop));
            });
        }
        (false, Ok(entity)) => {
            commands.entity(entity).despawn();
        }
        _ => {}
    }
}

fn accumulate_mouse(mut accum: ResMut<MouseAccum>, mouse: Res<AccumulatedMouseMotion>) {
    accum.0 += mouse.delta;
}

fn mouse_input_to_velocity(
    mut accum: ResMut<MouseAccum>,
    mut query: Query<&mut Velocity, With<PlayerMarker>>,
    config: Res<PlayerMovementConfig>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    accum.0.y = -accum.0.y;
    let mouse_delta = accum.0;
    accum.0 = Vec2::ZERO; // consume

    let Ok(mut velocity) = query.single_mut() else {
        return;
    };

    if mouse_delta.length_squared() > 0.01 {
        // Desired velocity from mouse movement
        let desired = mouse_delta * config.sensitivity * dt; // scale so sensitivity feels consistent
        let desired = desired.clamp_length_max(config.max_speed);

        // Accelerate toward desired velocity
        let accel = config.acceleration * dt;
        *velocity = velocity.lerp(desired, accel.min(1.0)).into();
    } else {
        // No input → decelerate toward zero
        let decel = config.deceleration * dt;
        *velocity = velocity.lerp(Vec2::ZERO, decel.min(1.0)).into();
    }

    // Hard clamp (safety)
    *velocity = velocity.clamp_length_max(config.max_speed).into();
}
