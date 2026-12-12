# Concept

This is the concept document.

## Game Mechanics

The game is a vertical scroll shoot'em up. You play a dragon on his journey through space.

## Graphics

In course of the game-jam we want to keep the number of assets low and focus on the dragons travel through space. However we require two layers (air and ground) from perspective of the game play mechanics. For this we use parallax scrolling of different layers.

1. Fast moving small space debris
2. Game Objects air
3. Nebula
4. Game Objects ground
5. Medium moving medium Space debris
6. Slow moving huge space debris
7. Stars

## Technical Concept

The game is developed with the Bevy Game Engine. TODO LINK

### Entities Overview

The game consists of the following main entities:

1. Dragon (the player)
2. Silicon-based Crystal, move on pre-defined paths, dodge or shoot
3. Silicon-Capsule, moves on pre-defined paths, shots projectiles
4. Variant A shoot to the front
5. Variant B shoot two times in 45 degree angle.

### Components

### Systems
