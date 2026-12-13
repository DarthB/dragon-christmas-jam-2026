//! Contains logic for the ingame editor

//use avian2d::debug_render::PhysicsDebugPlugin;
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::FilterQueryInspectorPlugin};

use crate::{PlayingState, craft::GameplayEntity};

#[derive(Component)]
pub(crate) struct EditorPreview;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((
        EguiPlugin::default(),
        FilterQueryInspectorPlugin::<With<EditorPreview>>::default()
            .run_if(in_state(PlayingState::Editor)),
        //PhysicsDebugPlugin,
    ))
    .add_systems(PreUpdate, toggle_editor)
    .add_systems(OnEnter(PlayingState::Editor), enter_editor)
    .add_systems(OnExit(PlayingState::Editor), exit_editor);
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
