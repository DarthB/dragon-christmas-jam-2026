//! A simple velocity based movement system

use bevy::{prelude::*, window::PrimaryWindow};
use std::ops::{Deref, DerefMut};

use crate::GameSet;

const BASE_VELOCITY: f32 = 150.;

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
    app.add_systems(Update, movement.in_set(GameSet::Movement));
}

fn movement(
    mut pos_and_velocity: Query<(&Velocity, &mut Transform, Option<&RestrictToWindow>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let half_h = window.height() * 0.5;

    for (velocity, mut transform, restrict) in &mut pos_and_velocity {
        transform.translation +=
            Vec3::new(velocity.x, velocity.y, 0.) * BASE_VELOCITY * time.delta_secs();

        if let Some(restrict) = restrict {
            transform.translation.x = transform
                .translation
                .x
                .clamp(-half_w + restrict.left, half_w - restrict.right);
            transform.translation.y = transform
                .translation
                .y
                .clamp(-half_h + restrict.bottom, half_h - restrict.top);
        }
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
