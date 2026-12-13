//! Shared playback volumes and spawn helpers for SFX and dialog.

use bevy::{audio::Volume, prelude::*};

pub(crate) const VOL_DIALOG: Volume = Volume::Decibels(0.0);
#[expect(dead_code, reason = "used by explosion SFX")]
pub(crate) const VOL_EXPLOSION: Volume = Volume::Decibels(-6.0);
pub(crate) const VOL_FIREBALL: Volume = Volume::Decibels(-24.0);
pub(crate) const VOL_MG_LOOP: Volume = Volume::Decibels(-14.0);
#[expect(dead_code, reason = "used by impact SFX")]
pub(crate) const VOL_IMPACT_FIRE: Volume = Volume::Decibels(-12.0);
#[expect(dead_code, reason = "used by impact SFX")]
pub(crate) const VOL_IMPACT_ROCK: Volume = Volume::Decibels(-20.0);

pub(crate) fn oneshot(
    source: Handle<AudioSource>,
    volume: Volume,
) -> (AudioPlayer, PlaybackSettings) {
    (
        AudioPlayer::new(source),
        PlaybackSettings::DESPAWN.with_volume(volume),
    )
}

pub(crate) fn looping(
    source: Handle<AudioSource>,
    volume: Volume,
) -> (AudioPlayer, PlaybackSettings) {
    (
        AudioPlayer::new(source),
        PlaybackSettings::LOOP.with_volume(volume),
    )
}
