//! The wave module is the level format: a catalog of timed event streams.

use std::{collections::HashSet, f32::consts::PI};

use bevy::prelude::*;
use rand::Rng as _;

use crate::{
    AppState, GameRng, GameSet, PlayingState,
    assets::GameAssets,
    combat::Combat,
    craft::{CraftId, Crafts, GameplayEntity, spawn_from_config},
    enemy::{AiBehavior, Direction, EnemyMarker},
    player::{PlayerMarker, PlayerWeapon},
    projectiles::Projectile,
    weapons::{Weapon, attach_weapons},
};

const PLAYER_MOVED_PX: f32 = 200.0;
const SPAWN_Y: f32 = 600.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), setup_wave)
        .add_systems(
            Update,
            (expire_wave_text, tick_wave, flush_wave_audio)
                .chain()
                .run_if(in_state(PlayingState::Normal))
                .in_set(GameSet::GameLogic),
        )
        .add_systems(OnExit(PlayingState::Normal), despawn_wave_ui);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum WaveId {
    Tutorial,
    FirstLevel,
}

const WAVE_ORDER: [WaveId; 2] = [WaveId::Tutorial, WaveId::FirstLevel];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogId {
    Intro,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WaitCondition {
    EnemiesCleared,
    PlayerMoved,
    WeaponFired,
    #[expect(dead_code, reason = "used by later wave scripts")]
    PlayerHealthBelow(f32),
}

#[derive(Clone)]
enum WaveEventKind {
    Spawn {
        craft: CraftId,
        pos: Vec2,
        ai: Option<AiBehavior>,
    },
    ShowText {
        text: &'static str,
        duration: f32,
        style: WaveTextStyle,
    },
    PlayDialog {
        dialog: DialogId,
    },
    AttachWeapon {
        projectile: CraftId,
    },
    Wait {
        conditions: Vec<WaitCondition>,
    },
}

#[derive(Clone, Copy)]
enum WaveTextStyle {
    Info,
    Splash,
}

#[derive(Clone)]
struct WaveEvent {
    time: f32,
    kind: WaveEventKind,
}

impl WaveEvent {
    fn spawn(time: f32, craft: CraftId, pos: Vec2, ai: Option<AiBehavior>) -> Self {
        Self {
            time,
            kind: WaveEventKind::Spawn { craft, pos, ai },
        }
    }

    fn text(time: f32, duration: f32, text: &'static str) -> Self {
        Self {
            time,
            kind: WaveEventKind::ShowText {
                text,
                duration,
                style: WaveTextStyle::Info,
            },
        }
    }

    fn splash(time: f32, duration: f32, text: &'static str) -> Self {
        Self {
            time,
            kind: WaveEventKind::ShowText {
                text,
                duration,
                style: WaveTextStyle::Splash,
            },
        }
    }

    fn wait(time: f32, conditions: impl Into<Vec<WaitCondition>>) -> Self {
        Self {
            time,
            kind: WaveEventKind::Wait {
                conditions: conditions.into(),
            },
        }
    }

    fn attach_weapon(time: f32, projectile: CraftId) -> Self {
        Self {
            time,
            kind: WaveEventKind::AttachWeapon { projectile },
        }
    }

    fn dialog(time: f32, dialog: DialogId) -> Self {
        Self {
            time,
            kind: WaveEventKind::PlayDialog { dialog },
        }
    }

    fn asteroid(time: f32, x: f32) -> Self {
        Self::spawn(time, CraftId::Asteroid, Vec2::new(x, SPAWN_Y), None)
    }

    fn space_thing(time: f32, x: f32, min_x: f32, max_x: f32) -> Self {
        Self::spawn(
            time,
            CraftId::SpaceThing,
            Vec2::new(x, SPAWN_Y),
            Some(AiBehavior::LeftRight(min_x, max_x)),
        )
    }
}

struct Wave {
    events: Vec<WaveEvent>,
}

impl Wave {
    fn from_events(events: impl IntoIterator<Item = WaveEvent>) -> Self {
        let mut events: Vec<WaveEvent> = events.into_iter().collect();
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        for event in &events {
            if let WaveEventKind::Wait { conditions } = &event.kind {
                assert!(
                    !conditions.is_empty(),
                    "Wait must have at least one condition"
                );
            }
        }
        Self { events }
    }
}

#[derive(Resource)]
pub(crate) struct Waves {
    tutorial: Wave,
    first_level: Wave,
}

impl Waves {
    fn jam_levels() -> Self {
        Self {
            tutorial: Wave::from_events([
                WaveEvent::text(0.5, 4.0, "Move the dragon with the mouse"),
                WaveEvent::wait(0.5, [WaitCondition::PlayerMoved]),
                WaveEvent::attach_weapon(0.5, CraftId::Rock),
                WaveEvent::text(0.5, 4.0, "Left click to shoot"),
                WaveEvent::wait(0.5, [WaitCondition::WeaponFired]),
                WaveEvent::dialog(0.5, DialogId::Intro),
                WaveEvent::text(0.75, 4.0, "Dodge or destory obstacles"),
                // Warmup — one threat at a time
                WaveEvent::asteroid(2.0, -300.0),
                WaveEvent::asteroid(3.5, 300.0),
                WaveEvent::asteroid(5.0, 0.0),
                WaveEvent::space_thing(6.5, 0.0, -200.0, 200.0),
                // Rest ~3s
                // Pairs — cover two lanes, then the middle
                WaveEvent::asteroid(11.0, -500.0),
                WaveEvent::asteroid(11.0, 500.0),
                WaveEvent::attach_weapon(12.5, CraftId::Fireball),
                WaveEvent::asteroid(12.5, -300.0),
                WaveEvent::asteroid(12.5, 300.0),
                WaveEvent::asteroid(14.0, 0.0),
                WaveEvent::space_thing(15.5, 0.0, -300.0, 300.0),
                // Rest ~3.5s
                // Zipper — steer the player across the screen, then back
                WaveEvent::asteroid(18.0, -500.0),
                WaveEvent::asteroid(18.7, -250.0),
                WaveEvent::asteroid(19.4, 0.0),
                WaveEvent::asteroid(20.1, 250.0),
                WaveEvent::asteroid(20.8, 500.0),
                WaveEvent::asteroid(23.0, 500.0),
                WaveEvent::asteroid(23.7, 250.0),
                WaveEvent::asteroid(24.4, 0.0),
                WaveEvent::asteroid(25.1, -250.0),
                WaveEvent::asteroid(25.8, -500.0),
                WaveEvent::wait(26.0, [WaitCondition::EnemiesCleared]),
            ]),
            first_level: Wave::from_events([
                WaveEvent::splash(0.0, 2.4, "WAVE 2"),
                WaveEvent::text(2.5, 2.6, "Fighting starts in upcoming versions."),
                WaveEvent::asteroid(4.0, -280.0),
                 WaveEvent::text(5.2, 2.6, "Enemies will shoot back."),
                WaveEvent::asteroid(7.0, 280.0),
                 WaveEvent::text(7.5, 2.6, "Unlock more powers, and gimicks"),
                WaveEvent::asteroid(9.0, 0.0),
                WaveEvent::wait(10.0, [WaitCondition::EnemiesCleared]),
            ]),
        }
    }

    fn get(&self, id: WaveId) -> &Wave {
        match id {
            WaveId::Tutorial => &self.tutorial,
            WaveId::FirstLevel => &self.first_level,
        }
    }
}

struct ActiveWait {
    conditions: Vec<WaitCondition>,
    player_start_pos: Option<Vec2>,
    projectiles_at_start: HashSet<Entity>,
}

#[derive(Resource)]
pub(crate) struct WavePlayback {
    current: WaveId,
    elapsed: f32,
    next: usize,
    waiting: Option<ActiveWait>,
    pending_dialogs: Vec<DialogId>,
    audio_unlocked: bool,
}

impl WavePlayback {
    fn new() -> Self {
        Self {
            current: WaveId::Tutorial,
            elapsed: 0.0,
            next: 0,
            waiting: None,
            pending_dialogs: Vec::new(),
            audio_unlocked: false,
        }
    }

    pub(crate) fn finished(&self, waves: &Waves) -> bool {
        self.waiting.is_none() && self.next >= waves.get(self.current).events.len()
    }

    pub(crate) fn campaign_complete(&self, waves: &Waves) -> bool {
        next_wave(self.current).is_none() && self.finished(waves)
    }
}

fn next_wave(id: WaveId) -> Option<WaveId> {
    let index = WAVE_ORDER.iter().position(|&wave| wave == id)?;
    WAVE_ORDER.get(index + 1).copied()
}

#[derive(Component)]
struct WaveUi;

#[derive(Component)]
struct TimedText {
    remaining: f32,
}

fn setup_wave(mut commands: Commands) {
    commands.insert_resource(Waves::jam_levels());
    commands.insert_resource(WavePlayback::new());
}

fn tick_wave(
    time: Res<Time>,
    mut playback: ResMut<WavePlayback>,
    waves: Res<Waves>,
    mut commands: Commands,
    crafts: Res<Crafts>,
    mut rng: ResMut<GameRng>,
    assets: Res<GameAssets>,
    mut player: Query<(Entity, &Transform, &Combat), With<PlayerMarker>>,
    enemies: Query<(), With<EnemyMarker>>,
    player_projectiles: Query<Entity, (With<Projectile>, With<PlayerWeapon>)>,
    attached_weapons: Query<&Weapon, With<PlayerWeapon>>,
    wave_ui: Query<Entity, With<WaveUi>>,
) {
    let mut allow_tick = playback.waiting.is_none();

    loop {
        if let Some(waiting) = playback.waiting.take() {
            if !wait_satisfied(&waiting, &player, &enemies, &player_projectiles) {
                playback.waiting = Some(waiting);
                return;
            }
        } else if allow_tick {
            playback.elapsed += time.delta_secs();
            allow_tick = false;
        }

        if playback.next >= waves.get(playback.current).events.len() {
            let Some(next_id) = next_wave(playback.current) else {
                return;
            };
            playback.current = next_id;
            playback.elapsed = 0.0;
            playback.next = 0;
            playback.waiting = None;
            allow_tick = false;
            continue;
        }
        let event = waves.get(playback.current).events[playback.next].clone();
        if event.time > playback.elapsed {
            return;
        }
        playback.next += 1;

        match &event.kind {
            WaveEventKind::Wait { conditions } => {
                playback.waiting = Some(snapshot_wait(
                    conditions.clone(),
                    &player,
                    &player_projectiles,
                ));
            }
            WaveEventKind::Spawn { craft, pos, ai } => {
                spawn_wave_craft(&mut commands, &crafts, &mut rng, *craft, *pos, *ai);
            }
            WaveEventKind::ShowText {
                text,
                duration,
                style,
            } => {
                show_wave_text(&mut commands, &wave_ui, text, *duration, *style);
            }
            WaveEventKind::PlayDialog { dialog } => {
                play_or_queue_dialog(&mut commands, &assets, &mut playback, *dialog);
            }
            WaveEventKind::AttachWeapon { projectile } => {
                attach_player_weapon(
                    &mut commands,
                    &crafts,
                    &mut player,
                    &attached_weapons,
                    *projectile,
                );
            }
        }
    }
}

fn snapshot_wait(
    conditions: Vec<WaitCondition>,
    player: &Query<(Entity, &Transform, &Combat), With<PlayerMarker>>,
    player_projectiles: &Query<Entity, (With<Projectile>, With<PlayerWeapon>)>,
) -> ActiveWait {
    ActiveWait {
        conditions,
        player_start_pos: player
            .single()
            .ok()
            .map(|(_, transform, _)| transform.translation.truncate()),
        projectiles_at_start: player_projectiles.iter().collect(),
    }
}

fn wait_satisfied(
    wait: &ActiveWait,
    player: &Query<(Entity, &Transform, &Combat), With<PlayerMarker>>,
    enemies: &Query<(), With<EnemyMarker>>,
    player_projectiles: &Query<Entity, (With<Projectile>, With<PlayerWeapon>)>,
) -> bool {
    wait.conditions.iter().all(|condition| match *condition {
        WaitCondition::EnemiesCleared => enemies.is_empty(),
        WaitCondition::PlayerMoved => {
            let Some(start) = wait.player_start_pos else {
                return false;
            };
            player.single().is_ok_and(|(_, transform, _)| {
                transform.translation.truncate().distance(start) >= PLAYER_MOVED_PX
            })
        }
        WaitCondition::WeaponFired => player_projectiles
            .iter()
            .any(|entity| !wait.projectiles_at_start.contains(&entity)),
        WaitCondition::PlayerHealthBelow(threshold) => player
            .single()
            .is_ok_and(|(_, _, combat)| combat.health < threshold),
    })
}

fn show_wave_text(
    commands: &mut Commands,
    wave_ui: &Query<Entity, With<WaveUi>>,
    text: &str,
    duration: f32,
    style: WaveTextStyle,
) {
    for entity in wave_ui {
        commands.entity(entity).despawn();
    }

    let (node, background, font_size, color) = match style {
        WaveTextStyle::Info => (
            Node {
                width: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            FontSize::Px(32.0),
            Color::WHITE,
        ),
        WaveTextStyle::Splash => (
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.0, 0.1, 0.42)),
            FontSize::Px(96.0),
            Color::srgb(1.0, 0.78, 0.22),
        ),
    };

    commands.spawn((
        node,
        background,
        WaveUi,
        GameplayEntity,
        TimedText {
            remaining: duration,
        },
        children![(
            Text::new(text),
            TextFont {
                font_size,
                ..default()
            },
            TextColor(color),
        )],
    ));
}

fn play_or_queue_dialog(
    commands: &mut Commands,
    assets: &GameAssets,
    playback: &mut WavePlayback,
    dialog: DialogId,
) {
    if playback.audio_unlocked {
        spawn_dialog(commands, assets, dialog);
    } else {
        playback.pending_dialogs.push(dialog);
    }
}

fn spawn_dialog(commands: &mut Commands, assets: &GameAssets, dialog: DialogId) {
    let handle = match dialog {
        DialogId::Intro => assets.story.clone(),
    };
    commands.spawn((
        AudioPlayer::new(handle),
        PlaybackSettings::DESPAWN,
        GameplayEntity,
    ));
}

fn attach_player_weapon(
    commands: &mut Commands,
    crafts: &Crafts,
    player: &mut Query<(Entity, &Transform, &Combat), With<PlayerMarker>>,
    attached: &Query<&Weapon, With<PlayerWeapon>>,
    projectile: CraftId,
) {
    let Ok((player_entity, _, _)) = player.single_mut() else {
        return;
    };
    if attached
        .iter()
        .any(|weapon| weapon.config.projectile == projectile)
    {
        warn!("Player weapon {projectile:?} is already attached, skipping");
        return;
    }
    let weapons: Vec<_> = crafts
        .get(CraftId::Dragon)
        .weapons
        .iter()
        .filter(|weapon| weapon.projectile == projectile)
        .cloned()
        .collect();
    attach_weapons(
        &mut commands.entity(player_entity),
        &weapons,
        (PlayerWeapon, GameplayEntity),
    );
}

fn spawn_wave_craft(
    commands: &mut Commands,
    crafts: &Crafts,
    rng: &mut GameRng,
    craft: CraftId,
    pos: Vec2,
    ai: Option<AiBehavior>,
) {
    let config = if craft == CraftId::Asteroid {
        let angle = rng.0.random_range(0.0..2. * PI);
        crafts.get_adapted(craft, |config| {
            config.rotation = angle;
        })
    } else {
        crafts.get(craft).clone()
    };

    match ai {
        Some(ai) => {
            spawn_from_config(
                commands,
                &config,
                pos,
                (GameplayEntity, EnemyMarker, ai, Direction::Left),
                (),
            );
        }
        None => {
            spawn_from_config(commands, &config, pos, (GameplayEntity, EnemyMarker), ());
        }
    }
}

fn expire_wave_text(
    time: Res<Time>,
    mut query: Query<(Entity, &mut TimedText), With<WaveUi>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut timed) in &mut query {
        timed.remaining -= dt;
        if timed.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn flush_wave_audio(
    mut playback: ResMut<WavePlayback>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if !playback.audio_unlocked
        && (mouse.get_just_pressed().len() > 0 || keys.get_just_pressed().len() > 0)
    {
        playback.audio_unlocked = true;
    }
    if !playback.audio_unlocked {
        return;
    }
    let pending = std::mem::take(&mut playback.pending_dialogs);
    for dialog in pending {
        spawn_dialog(&mut commands, &assets, dialog);
    }
}

fn despawn_wave_ui(mut commands: Commands, wave_ui: Query<Entity, With<WaveUi>>) {
    for entity in &wave_ui {
        commands.entity(entity).despawn();
    }
}
