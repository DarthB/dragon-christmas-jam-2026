use avian2d::PhysicsPlugins;
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{
        CursorGrabMode, CursorOptions, PresentMode, PrimaryWindow, WindowMode, WindowResolution,
    },
};

#[cfg(target_arch = "wasm32")]
use bevy::{
    asset::AssetMetaCheck,
    log::{Level, LogPlugin},
};

use crate::{assets::load_assets, craft::init_crafts};

use rand::SeedableRng;
use rand::rngs::StdRng;

mod assets;
mod audio;
mod collision;
mod combat;
mod craft;
mod editor;
mod enemy;
mod layer;
mod movement;
mod player;
mod projectiles;
mod wave;
mod weapons;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum GameSet {
    InputAndAi,
    Movement,
    Collision,
    GameLogic,
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum AppState {
    #[default]
    Loading,
    _Startscreen,
    Playing,
}

#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(AppState = AppState::Playing)]
enum PlayingState {
    #[default]
    Normal,
    _Pause,
    Won,
    GameOver,
    Editor,
}

#[derive(Resource)]
pub(crate) struct GameRng(StdRng);

fn main() {
    let sets = (
        GameSet::InputAndAi,
        GameSet::Movement,
        GameSet::Collision,
        GameSet::GameLogic,
    );

    let default_plugin = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Dragon - Call of the Shadows".into(),
            mode: WindowMode::Windowed, // or WindowedFullscreen / Fullscreen
            focused: true,              // request focus on start
            present_mode: PresentMode::AutoVsync,
            resolution: WindowResolution::new(1600, 900),
            ..default()
        }),
        ..default()
    });

    #[cfg(target_arch = "wasm32")]
    let default_plugin = default_plugin
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        })
        .set(LogPlugin {
            level: Level::INFO,
            filter: "wgpu=error,naga=warn,bevy_core_pipeline=error,bevy_pbr=error".to_string(),
            ..default()
        });

    App::new()
        .insert_resource(GameRng(StdRng::from_os_rng()))
        .configure_sets(
            FixedUpdate,
            sets.chain().run_if(in_state(AppState::Playing)),
        )
        .configure_sets(Update, sets.chain().run_if(in_state(AppState::Playing)))
        .add_plugins((
            default_plugin,
            PhysicsPlugins::default(),
            collision::plugin,
            combat::plugin,
            craft::plugin,
            editor::plugin,
            enemy::plugin,
            layer::plugin,
            movement::plugin,
            player::plugin,
            projectiles::plugin,
            wave::plugin,
            weapons::plugin,
        ))
        .insert_state(AppState::default())
        .insert_state(PlayingState::default())
        .add_systems(
            PreUpdate,
            transition_from_gameover
                .run_if(in_state(PlayingState::GameOver).or_else(in_state(PlayingState::Won))),
        )
        .add_systems(PreStartup, (load_assets, init_crafts).chain())
        .add_systems(PreUpdate, manage_cursor)
        .add_systems(Update, screenshot_on_key_p)
        .add_systems(OnEnter(AppState::Loading), finish_loading)
        .add_systems(OnEnter(PlayingState::GameOver), show_game_over)
        .add_systems(OnExit(PlayingState::GameOver), despawn_gameover)
        .add_systems(OnEnter(PlayingState::Won), show_game_over)
        .add_systems(OnExit(PlayingState::Won), despawn_gameover)
        .run();
}

fn transition_from_gameover(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_app: ResMut<NextState<AppState>>,
    mut next_playing: ResMut<NextState<PlayingState>>,
    #[cfg(not(target_arch = "wasm32"))] mut exit: MessageWriter<AppExit>,
) {
    if keys.pressed(KeyCode::Enter) {
        next_playing.set(PlayingState::Normal);
        next_app.set(AppState::Playing);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

#[derive(Component)]
struct GameOverText;

fn show_game_over(mut commands: Commands, state: Res<State<PlayingState>>) {
    let text = match state.get() {
        PlayingState::Won => "YOU WON",
        PlayingState::GameOver => "GAME OVER",
        _ => unreachable!(),
    };

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(48.),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        GameOverText,
        children![
            (
                Text::new(text),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ),
            (
                Text::new("Return to Restart, Escape to End"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ),
        ],
    ));
}

fn despawn_gameover(mut commands: Commands, query: Query<Entity, With<GameOverText>>) {
    // Despawn every gameplay entity
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn finish_loading(
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    commands.spawn(Camera2d);

    if let Ok(mut window) = windows.single_mut() {
        window.focused = true;
    }

    // assets + resources are now guaranteed to exist
    next.set(AppState::Playing);
}

fn manage_cursor(
    mut cursor: Single<&mut CursorOptions>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let Ok(window) = windows.single() else { return };

    // click inside the focused window → lock
    if mouse.just_pressed(MouseButton::Left) && window.focused {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }

    // escape → release
    if keys.just_pressed(KeyCode::Escape) {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }

    // keep the lock alive while the window is focused
    // (macOS can drop it on click or focus changes)
    if window.focused && cursor.grab_mode == CursorGrabMode::Locked {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn screenshot_on_key_p(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    mut counter: Local<u32>,
) {
    if input.just_pressed(KeyCode::KeyP) {
        let path = format!("screenshots/screenshot-{}.png", *counter);
        *counter += 1;

        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}
