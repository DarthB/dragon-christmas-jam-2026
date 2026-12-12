use avian2d::{PhysicsPlugins, debug_render::PhysicsDebugPlugin};
use bevy::{
    ecs::schedule::ScheduleLabel,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::assets::load_assets;

use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::FilterQueryInspectorPlugin};
use rand::SeedableRng;
use rand::rngs::StdRng;

mod assets;
mod collision;
mod combat;
mod craft;
mod enemy;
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
    Startscreen,
    Playing,
}

#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(AppState = AppState::Playing)]
enum PlayingState {
    #[default]
    Normal,
    Pause,
    GameOver,
    Editor,
}

#[derive(Resource)]
pub(crate) struct GameRng(StdRng);

#[derive(Component)]
struct GameplayEntity;

#[derive(Component)]
struct EditorPreview;

fn main() {
    let sets = (
        GameSet::InputAndAi,
        GameSet::Movement,
        GameSet::Collision,
        GameSet::GameLogic,
    );
    App::new()
        .insert_resource(GameRng(StdRng::from_os_rng()))
        .configure_sets(
            FixedUpdate,
            sets.clone().chain().run_if(in_state(AppState::Playing)),
        )
        .configure_sets(Update, sets.chain().run_if(in_state(AppState::Playing)))
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            PhysicsDebugPlugin::default(),
            EguiPlugin::default(),
            FilterQueryInspectorPlugin::<With<EditorPreview>>::default()
                .run_if(in_state(PlayingState::Editor)),
            craft::plugin,
            collision::plugin,
            player::plugin,
            movement::plugin,
            enemy::plugin,
        ))
        .insert_state(AppState::default())
        .insert_state(PlayingState::default())
        .add_systems(
            PreUpdate,
            restart_from_gameover.run_if(in_state(PlayingState::GameOver)),
        )
        .add_systems(PreStartup, (load_assets, hide_cursor).chain())
        .add_systems(PreUpdate, (toggle_editor, exit))
        .add_systems(OnEnter(AppState::Loading), finish_loading)
        .add_systems(OnEnter(PlayingState::Editor), enter_editor)
        .add_systems(OnExit(PlayingState::Editor), exit_editor)
        .add_systems(OnEnter(PlayingState::GameOver), show_game_over)
        .add_systems(OnExit(PlayingState::GameOver), despawn_gameover)
        .run();
}

fn hide_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

fn toggle_editor(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<PlayingState>>,
    mut next: ResMut<NextState<PlayingState>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    if keys.just_pressed(KeyCode::F1) {
        let next_state = match state.get() {
            PlayingState::Normal => PlayingState::Editor,
            PlayingState::Editor => PlayingState::Normal,
            _ => return,
        };
        next.set(next_state);

        // Free the cursor in the editor so you can interact with the inspector
        match next_state {
            PlayingState::Editor => {
                cursor_options.visible = true;
                cursor_options.grab_mode = CursorGrabMode::None;
            }
            PlayingState::Normal => {
                cursor_options.visible = false;
                cursor_options.grab_mode = CursorGrabMode::Locked;
            }
            _ => unreachable!("Shouldn't be possibe as we return earlier"),
        }
    }
}

fn exit(mut exit: MessageWriter<AppExit>, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn restart_from_gameover(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_app: ResMut<NextState<AppState>>,
    mut next_playing: ResMut<NextState<PlayingState>>,
) {
    if keys.pressed(KeyCode::Enter) {
        next_playing.set(PlayingState::Normal);
        next_app.set(AppState::Playing);
    }
}

fn enter_editor(mut commands: Commands, gameplay: Query<Entity, With<GameplayEntity>>) {
    // Hide every gameplay entity
    for entity in &gameplay {
        commands.entity(entity).insert(Visibility::Hidden);
    }

    // Spawn (or unhide) one dedicated preview
    commands.spawn((
        // craft factory call
        EditorPreview,
        Visibility::Visible,
    ));
}

fn exit_editor(
    mut commands: Commands,
    gameplay: Query<Entity, With<GameplayEntity>>,
    previews: Query<Entity, With<EditorPreview>>,
) {
    // Restore gameplay entities
    for entity in &gameplay {
        commands.entity(entity).insert(Visibility::Inherited); // or Visible
    }

    // Remove the preview
    for entity in &previews {
        commands.entity(entity).despawn();
    }
}

#[derive(Component)]
struct GameOverText;

fn show_game_over(mut commands: Commands) {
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
                Text::new("GAME OVER"),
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

fn finish_loading(mut commands: Commands, mut next: ResMut<NextState<AppState>>) {
    commands.spawn(Camera2d);
    // assets + resources are now guaranteed to exist
    next.set(AppState::Playing);
}
