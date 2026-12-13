//! The weapon module describes weapons and what projectiles they spawn

use bevy::prelude::*;

use crate::{
    GameSet, PlayingState,
    assets::GameAssets,
    audio::{VOL_FIREBALL, oneshot},
    craft::{CraftId, Crafts, GameplayEntity, spawn_from_config},
    player::PlayerWeapon,
    projectiles::Projectile,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        fire_weapons
            .run_if(in_state(PlayingState::Normal))
            .in_set(GameSet::InputAndAi),
    );
}

#[derive(Clone)]
pub(crate) struct WeaponConfig {
    pub offset: Vec2,    // spawn point relative to the entity
    pub fire_rate: f32,  // shots per second
    pub direction: Vec2, // (0, 1) for player
    pub speed: f32,
    pub start_active: bool,  //
    pub projectile: CraftId, // which CraftConfig to spawn
}

#[derive(Component)]
pub struct Weapon {
    pub config: WeaponConfig, // offset, fire_rate, projectile CraftId
    pub active: bool,         // toggled by input or external effects
    pub cooldown: f32,        // time until next shot
}

pub(crate) fn attach_weapons(
    commands: &mut EntityCommands,
    weapons: &[WeaponConfig],
    extra: impl Bundle + Clone,
) {
    for weapon in weapons {
        commands.with_children(|parent| {
            parent.spawn((
                Weapon {
                    config: weapon.clone(),
                    active: weapon.start_active,
                    cooldown: 0.0,
                },
                Transform::from_translation(weapon.offset.extend(0.0)),
                extra.clone(),
            ));
        });
    }
}

fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    crafts: Res<Crafts>,
    assets: Res<GameAssets>,
    mut weapons: Query<(&mut Weapon, &GlobalTransform)>,
) {
    let dt = time.delta_secs();

    for (mut weapon, global) in &mut weapons {
        if !weapon.active {
            continue;
        }

        weapon.cooldown -= dt;
        if weapon.cooldown > 0.0 {
            continue;
        }

        let config = crafts.get_adapted(weapon.config.projectile, |config| {
            config.velocity = weapon.config.direction * weapon.config.speed;
        });
        let spawn_pos = global.translation().truncate(); // already includes offset

        spawn_from_config(
            &mut commands,
            &config,
            spawn_pos,
            (
                GameplayEntity,
                PlayerWeapon,
                Projectile {
                    lifetime: config.projectile.as_ref().unwrap().lifetime,
                    damage: config.projectile.as_ref().unwrap().damage,
                    kind: weapon.config.projectile.try_into().unwrap(),
                },
            ),
            (),
        );
        if weapon.config.projectile == CraftId::Fireball {
            commands.spawn((
                oneshot(assets.snd_fireball.clone(), VOL_FIREBALL),
                GameplayEntity,
            ));
        }
        weapon.cooldown += 1.0 / weapon.config.fire_rate;
    }
}
