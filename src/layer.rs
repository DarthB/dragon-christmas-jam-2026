//! Render-order layers. 0 is game objects in the air.
//!
//! Z = `layer * LAYER_Z_STEP`. Reserved indices stay unused until those layers spawn.

use bevy::{prelude::*, transform::TransformSystems, window::PrimaryWindow};

use crate::assets::GameAssets;

pub(crate) const LAYER_Z_STEP: f32 = 10.0;

#[expect(dead_code, reason = "reserved for later layers")]
pub(crate) const LAYER_DEBRIS_SMALL: i32 = 1;
#[expect(dead_code, reason = "reserved for later layers")]
pub(crate) const LAYER_GAME_AIR: i32 = 0;
pub(crate) const LAYER_NEBULA: i32 = -1;
#[expect(dead_code, reason = "reserved for later layers")]
pub(crate) const LAYER_GAME_GROUND: i32 = -2;
#[expect(dead_code, reason = "reserved for later layers")]
pub(crate) const LAYER_DEBRIS_MEDIUM: i32 = -3;
#[expect(dead_code, reason = "reserved for later layers")]
pub(crate) const LAYER_DEBRIS_HUGE: i32 = -4;
pub(crate) const LAYER_STARS: i32 = -5;

const STAR_SCROLL_SPEED: f32 = 24.0;
const NEBULA_SCROLL_SPEED: f32 = 64.0;
const NEBULA_ALPHA: f32 = 0.35;

#[derive(Component)]
struct ScrollingBackground {
    speed: f32,
    wrap_height: f32,
}

const SHADOW_ALPHA: f32 = 0.5;
const SHADOW_DISTANCE: f32 = 196.0;
const SHADOW_DIR: Vec2 = Vec2::new(1.0, -1.0);
const SHADOW_Z: f32 = -5.0;

#[derive(Component)]
struct CraftShadow;

pub(crate) fn layer_z(layer: i32) -> f32 {
    layer as f32 * LAYER_Z_STEP
}

pub(crate) fn spawn_shadow(parent: &mut ChildSpawnerCommands, image: Handle<Image>) {
    parent.spawn((
        Sprite {
            image,
            color: Color::srgba(0.0, 0.0, 0.0, SHADOW_ALPHA),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, SHADOW_Z),
        CraftShadow,
    ));
}

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::BLACK))
        .add_systems(Update, (setup_background, scroll_background).chain())
        .add_systems(
            PostUpdate,
            align_shadows.before(TransformSystems::Propagate),
        );
}

fn shadow_local_translation(parent: &Transform) -> Vec3 {
    let world_offset = SHADOW_DIR.normalize() * SHADOW_DISTANCE;
    let local = parent
        .rotation
        .inverse()
        .mul_vec3((world_offset / parent.scale.x).extend(0.0));
    Vec3::new(local.x, local.y, SHADOW_Z)
}

fn align_shadows(
    mut shadows: Query<(&ChildOf, &mut Transform), With<CraftShadow>>,
    casters: Query<&Transform, Without<CraftShadow>>,
) {
    for (child_of, mut transform) in &mut shadows {
        let Ok(parent) = casters.get(child_of.parent()) else {
            continue;
        };
        transform.translation = shadow_local_translation(parent);
    }
}

fn setup_background(
    mut commands: Commands,
    assets: Res<GameAssets>,
    images: Res<Assets<Image>>,
    existing: Query<(), With<ScrollingBackground>>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    if !existing.is_empty() {
        return;
    }
    let Ok(window) = window.single() else {
        return;
    };
    let Some(stars) = images.get(&assets.background) else {
        return;
    };
    let Some(nebula) = images.get(&assets.nebula) else {
        return;
    };

    let width = window.width();
    spawn_layer(
        &mut commands,
        assets.background.clone(),
        stars.size_f32(),
        width,
        layer_z(LAYER_STARS),
        STAR_SCROLL_SPEED,
        Color::WHITE,
    );
    spawn_layer(
        &mut commands,
        assets.nebula.clone(),
        nebula.size_f32(),
        width,
        layer_z(LAYER_NEBULA),
        NEBULA_SCROLL_SPEED,
        Color::srgba(1.0, 1.0, 1.0, NEBULA_ALPHA),
    );
}

fn spawn_layer(
    commands: &mut Commands,
    image: Handle<Image>,
    texture_size: Vec2,
    window_width: f32,
    z: f32,
    speed: f32,
    color: Color,
) {
    let scale = window_width / texture_size.x;
    let display_size = texture_size * scale;
    let sprite = Sprite {
        image,
        custom_size: Some(display_size),
        color,
        ..default()
    };

    for i in 0..2 {
        commands.spawn((
            sprite.clone(),
            Transform::from_xyz(0.0, i as f32 * display_size.y, z),
            ScrollingBackground {
                speed,
                wrap_height: display_size.y,
            },
        ));
    }
}

fn scroll_background(mut query: Query<(&mut Transform, &ScrollingBackground)>, time: Res<Time>) {
    for (mut transform, bg) in &mut query {
        transform.translation.y -= bg.speed * time.delta_secs();
        if transform.translation.y <= -bg.wrap_height {
            transform.translation.y += bg.wrap_height * 2.0;
        }
    }
}
