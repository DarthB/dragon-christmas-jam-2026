//! The player module contains the input processing of the player and details like score, money and name.
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use crate::{GameSet, assets::GameAssets, movement::Velocity};

#[derive(Component)]
pub(crate) struct PlayerMarker;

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
            sensitivity: 3.,
            max_speed: 10.0,
            acceleration: 3.0,
            deceleration: 4.0,
            horizontal_edge: 64.,
            vertical_edge: 128.,
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PlayerMovementConfig>().add_systems(
        Update,
        (player_input, mouse_movement_for_player).in_set(GameSet::InputAndAi),
    );
}

fn player_input(
    mouse: Res<ButtonInput<MouseButton>>,
    _keys: Res<ButtonInput<KeyCode>>,
    assets: Res<GameAssets>,
    mut commands: Commands,
) {
    if mouse.just_pressed(MouseButton::Left) {
        commands.spawn(Sprite::from_image(assets.fireball.clone()));
    }
}

fn mouse_movement_for_player(
    mut query: Query<&mut Velocity, With<PlayerMarker>>,
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    config: Res<PlayerMovementConfig>,
    time: Res<Time>,
) {
    let Ok(mut velocity) = query.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    let mut mouse_delta = accumulated_mouse_motion.delta;
    mouse_delta.y = -mouse_delta.y;

    if mouse_delta.length_squared() > 0.01 {
        // Desired velocity from mouse movement
        let desired = mouse_delta * config.sensitivity / dt; // scale so sensitivity feels consistent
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
