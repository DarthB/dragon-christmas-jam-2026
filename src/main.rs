use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (ai_to_movement, player_movement, input_to_movement))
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
struct Movement(Vec2);

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite::from_image(asset_server.load("ducky.png")),
        Transform::from_xyz(-400., 0., 0.),
        PlayerMarker,
        Movement(Vec2::ZERO),
    ));

    commands.spawn((
        Sprite::from_image(asset_server.load("ducky.png")),
        Transform::from_xyz(0., 0., 0.),
        Direction::Right,
        Movement(Vec2::ZERO),
    ));
}

fn player_movement(time: Res<Time>, mut player_position: Query<(&Movement, &mut Transform)>) {
    for (mov, mut transform) in &mut player_position {
        transform.translation += Vec3::new(mov.0.x, mov.0.y, 0.) * 150. * time.delta_secs();
    }
}

/// The sprite is animated by changing its translation depending on the time that has passed since
/// the last frame.
fn ai_to_movement(mut sprite_position: Query<(&mut Direction, &mut Movement, &Transform)>) {
    for (mut logo, mut movement, transform) in &mut sprite_position {
        movement.0.x = match *logo {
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

fn input_to_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut sprite_movement: Query<&mut Movement, With<PlayerMarker>>,
) {
    let x = if keyboard_input.pressed(KeyCode::KeyA) {
        -1.
    } else if keyboard_input.pressed(KeyCode::KeyD) {
        1.
    } else {
        0.
    };
    let y = if keyboard_input.pressed(KeyCode::KeyW) {
        1.
    } else if keyboard_input.pressed(KeyCode::KeyS) {
        -1.
    } else {
        0.
    };

    for mut movement in &mut sprite_movement {
        movement.0 = Vec2::new(x, y);
    }
}
