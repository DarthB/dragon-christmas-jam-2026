//! A velocity based movement system that uses fixed time updates and per frame interpolation.

use bevy::{prelude::*, window::PrimaryWindow};
use std::ops::{Deref, DerefMut};

use crate::{GameSet, PlayingState};

const BASE_VELOCITY: f32 = 150.;

#[derive(Component, Default)]
pub(crate) struct FixedTransform {
    pub current: Transform,
    pub previous: Transform,
}

#[derive(Component)]
pub(crate) struct Velocity {
    inner: Vec2,
}

#[derive(Component)]
pub(crate) struct RestrictToWindow {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

impl RestrictToWindow {
    pub(crate) fn horizontal_and_vertical(horizontal: f32, vertical: f32) -> Self {
        RestrictToWindow {
            left: horizontal,
            right: horizontal,
            top: vertical,
            bottom: vertical,
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        integrate_movement
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::Movement),
    )
    .add_systems(
        Update,
        interpolate_movement
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::Movement),
    );
}
fn integrate_movement(
    mut query: Query<(&Velocity, &mut FixedTransform, Option<&RestrictToWindow>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
) {
    let Ok(window) = windows.single() else { return };
    let half_w = window.width() * 0.5;
    let half_h = window.height() * 0.5;
    let dt = time.delta_secs();

    for (velocity, mut fixed, restrict) in &mut query {
        fixed.previous = fixed.current;

        fixed.current.translation += Vec3::new(velocity.x, velocity.y, 0.0) * BASE_VELOCITY * dt;

        if let Some(r) = restrict {
            fixed.current.translation.x = fixed
                .current
                .translation
                .x
                .clamp(-half_w + r.left, half_w - r.right);
            fixed.current.translation.y = fixed
                .current
                .translation
                .y
                .clamp(-half_h + r.bottom, half_h - r.top);
        }
    }
}

fn interpolate_movement(
    mut query: Query<(&mut Transform, &FixedTransform)>,
    time: Res<Time<Fixed>>,
) {
    let alpha = time.overstep_fraction();

    for (mut transform, fixed) in &mut query {
        transform.translation = fixed
            .previous
            .translation
            .lerp(fixed.current.translation, alpha);
        transform.rotation = fixed.previous.rotation.slerp(fixed.current.rotation, alpha);
    }
}

impl Deref for Velocity {
    type Target = Vec2;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for Velocity {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl From<Vec2> for Velocity {
    fn from(value: Vec2) -> Self {
        Velocity { inner: value }
    }
}
