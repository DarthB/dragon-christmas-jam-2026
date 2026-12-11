use std::ops::{Deref, DerefMut};

use bevy::{input::{mouse::AccumulatedMouseMotion}, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};

#[derive(Resource)]
struct GameAssets {
    // Player
    dragon: Handle<Image>,

    // Projectiles
    fireball: Handle<Image>,
    iceball: Handle<Image>,

    // Enemies / debris (add as needed)
    asteroid_small: Handle<Image>,
    asteroid_medium: Handle<Image>,

    // Sounds
    story: Handle<AudioSource>,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<MovementConfig>()
        .add_systems(Startup, (load_assets, setup, hide_cursor).chain())
        .add_systems(
            Update,
            (
                ai_to_movement,
                player_movement,
                mouse_movement_for_player,
                player_input,
            ),
        )
        .run();
}

#[derive(Component)]
enum Direction {
    Left,
    Right,
}

#[derive(Component)]
struct PlayerMarker;

#[derive(Component)]
struct Velocity {
    inner: Vec2,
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

fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameAssets {
        dragon: asset_server.load("dragon.png"),
        fireball: asset_server.load("projectiles/fireball.png"),
        iceball: asset_server.load("projectiles/iceball.png"),
        asteroid_small: asset_server.load("debris/debris-1.png"),
        asteroid_medium: asset_server.load("debris/debris-2.png"),
        story: asset_server.load("story/dragon_intro.mp3"),
    });
}

fn setup(mut commands: Commands, assets: Res<GameAssets>) {
    commands.spawn(Camera2d);

    let mut sprite = Sprite::from_image(assets.dragon.clone());
    sprite.color = Color::srgb(1.0, 0.4, 0.1);

    commands.spawn((
        sprite,
        Transform::from_xyz(-400., 0., 0.).with_scale(Vec3::ONE * 0.25),
        PlayerMarker,
        Velocity::from(Vec2::ZERO),
    ));

    commands.spawn(AudioPlayer::new(
        assets.story.clone(),
    ));
}

fn player_movement(time: Res<Time>, mut player_position: Query<(&Velocity, &mut Transform)>) {
    for (mov, mut transform) in &mut player_position {
        transform.translation += Vec3::new(mov.x, mov.y, 0.) * 150. * time.delta_secs();
    }
}

/// The sprite is animated by changing its translation depending on the time that has passed since
/// the last frame.
fn ai_to_movement(mut sprite_position: Query<(&mut Direction, &mut Velocity, &Transform)>) {
    for (mut logo, mut movement, transform) in &mut sprite_position {
        movement.x = match *logo {
            Direction::Right => 1.,
            Direction::Left => -1.,
        };

        if transform.translation.x < -200. {
            *logo = Direction::Right;
        } else if transform.translation.x > 200. {
            *logo = Direction::Left;
        }
    }
}

#[derive(Resource)]
struct MovementConfig {
    sensitivity: f32,
    max_speed: f32,
    acceleration: f32, // higher = snappier response
    deceleration: f32, // higher = stops faster
    window_edge: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            sensitivity: 3.,
            max_speed: 10.0,
            acceleration: 3.0,
            deceleration: 4.0,
            window_edge: 128.,
        }
    }
}

fn hide_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

fn player_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<GameAssets>,
    mut commands: Commands,
) {
    if mouse.just_pressed(MouseButton::Left) {
        commands.spawn(Sprite::from_image(assets.fireball.clone()));
    }
}

fn mouse_movement_for_player(
    mut query: Query<(&mut Transform, &mut Velocity), With<PlayerMarker>>,
    window: Query<&Window, With<PrimaryWindow>>,
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    config: Res<MovementConfig>,
    time: Res<Time>,
) {
    let Ok(window) = window.single() else { return; };
    let Ok((mut transform, mut velocity)) = query.single_mut() else {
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

    // Apply movement
    transform.translation.x += velocity.x * dt;
    transform.translation.y += velocity.y * dt;

    let half_w = window.width() * 0.5;
    let half_h = window.height() * 0.5;
    transform.translation.x = transform.translation.x.clamp(-half_w + config.window_edge, half_w - config.window_edge);
    transform.translation.y = transform.translation.y.clamp(-half_h + config.window_edge, half_h - config.window_edge);
}
