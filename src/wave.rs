//! The wave module is the level format: a catalog of timed event streams.

use std::f32::consts::PI;

use bevy::prelude::*;
use rand::Rng as _;

use crate::{
    AppState, GameRng, GameSet, PlayingState,
    craft::{CraftId, Crafts, GameplayEntity, spawn_from_config},
    enemy::{AiBehavior, Direction, EnemyMarker},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), setup_wave)
        .add_systems(
            Update,
            tick_wave
                .run_if(in_state(PlayingState::Normal))
                .in_set(GameSet::GameLogic),
        );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum WaveId {
    Tutorial,
    #[expect(dead_code, reason = "started when wave transitions land")]
    FirstLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(dead_code, reason = "played once PlayDialog is implemented")]
pub(crate) enum DialogId {
    Intro,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WaitCondition {
    #[expect(dead_code, reason = "used when Wait is implemented")]
    EnemiesCleared,
    PlayerMoved,
    WeaponFired,
    #[expect(dead_code, reason = "used when Wait is implemented")]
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
        #[expect(dead_code, reason = "used when ShowText is implemented")]
        text: &'static str,
        #[expect(dead_code, reason = "used when ShowText is implemented")]
        duration: f32,
    },
    PlayDialog {
        #[expect(dead_code, reason = "used when PlayDialog is implemented")]
        dialog: DialogId,
    },
    AttachWeapon {
        #[expect(dead_code, reason = "used when AttachWeapon is implemented")]
        projectile: CraftId,
    },
    Wait {
        conditions: Vec<WaitCondition>,
    },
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
            kind: WaveEventKind::ShowText { text, duration },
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

    #[expect(dead_code, reason = "used once FirstLevel dialog is authored")]
    fn dialog(time: f32, dialog: DialogId) -> Self {
        Self {
            time,
            kind: WaveEventKind::PlayDialog { dialog },
        }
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
                WaveEvent::spawn(2.0, CraftId::Asteroid, Vec2::new(300.0, 400.0), None),
                WaveEvent::spawn(2.0, CraftId::Asteroid, Vec2::new(-150.0, 500.0), None),
                WaveEvent::spawn(2.5, CraftId::Asteroid, Vec2::new(0.0, 600.0), None),
                WaveEvent::spawn(
                    5.0,
                    CraftId::SpaceThing,
                    Vec2::new(0.0, 800.0),
                    Some(AiBehavior::LeftRight(-200.0, 200.0)),
                ),
            ]),
            first_level: Wave::from_events([]),
        }
    }

    fn get(&self, id: WaveId) -> &Wave {
        match id {
            WaveId::Tutorial => &self.tutorial,
            WaveId::FirstLevel => &self.first_level,
        }
    }
}

#[expect(dead_code, reason = "Wait dispatch lands in a later step")]
struct ActiveWait {
    conditions: Vec<WaitCondition>,
}

#[derive(Resource)]
pub(crate) struct WavePlayback {
    current: WaveId,
    elapsed: f32,
    next: usize,
    waiting: Option<ActiveWait>,
}

impl WavePlayback {
    fn new() -> Self {
        Self {
            current: WaveId::Tutorial,
            elapsed: 0.0,
            next: 0,
            waiting: None,
        }
    }

    pub(crate) fn finished(&self, waves: &Waves) -> bool {
        self.waiting.is_none() && self.next >= waves.get(self.current).events.len()
    }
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
) {
    if playback.waiting.is_some() {
        return;
    }

    playback.elapsed += time.delta_secs();

    while playback.next < waves.get(playback.current).events.len() {
        let event = waves.get(playback.current).events[playback.next].clone();
        if event.time > playback.elapsed {
            break;
        }
        dispatch_event(&event, &mut commands, &crafts, &mut rng);
        playback.next += 1;
    }
}

fn dispatch_event(event: &WaveEvent, commands: &mut Commands, crafts: &Crafts, rng: &mut GameRng) {
    match &event.kind {
        WaveEventKind::Spawn { craft, pos, ai } => {
            spawn_wave_craft(commands, crafts, rng, *craft, *pos, *ai);
        }
        WaveEventKind::ShowText { .. }
        | WaveEventKind::PlayDialog { .. }
        | WaveEventKind::AttachWeapon { .. }
        | WaveEventKind::Wait { .. } => {}
    }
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
