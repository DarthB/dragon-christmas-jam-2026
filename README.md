# Dragon - Call of the Shadows

A vertical-scrolling shoot-'em-up for the [Dragons Christmas Jam 2026](https://itch.io/jam/dragons-christmas-jam-2026).

You play as a newly appointed member of the Dragon's Council, granted elemental powers and sent to free humanity from silicate machines that have enslaved Earth. Fly through space, dodge debris, and unleash stone and elemental projectiles against waves of enemies.

This is also a personal tribute to the classic DOS game *Raptor: Call of the Shadows*.  
[Watch the original on YouTube](https://www.youtube.com/watch?v=zKRrvufRAhg)

**Play it:** [itch.io page](https://your-itch-url-here)  
**Source:** [GitHub](https://github.com/DarthB/dragon-christmas-jam-2026)

## Controls

- **Mouse movement** — Move the dragon (speed is capped)
- **Left click** — Fire stone projectiles and selected major weapon
- **Mouse wheel** — Cycle major weapons

## Story

As the newest member of the Dragon's Council, your mission is to safeguard individualism and freedom for all intelligent species of the universe. After centuries of study and training the Council rewarded you by granting access to the elemental powers. There is a dire need for those powers: just yesterday the Council received word that silicate-based machines rose and enslaved humanity, a primitive species still bound to its home world. The Council has named you their protector.

## Wave System

Levels are driven by a simple, data-oriented wave format. Each wave is a timed sequence of events that can:

- Spawn enemies or obstacles at specific positions with optional AI behaviors
- Display tutorial text
- Attach new weapons to the player
- Wait for player actions (movement, firing, clearing enemies, health thresholds, etc.)
- Trigger dialog sequences

The format keeps level design declarative and easy to extend. The tutorial wave demonstrates the approach: it teaches movement and shooting through timed text and wait conditions before introducing the first enemies.

## Credits & Tools

- Built with the [Bevy](https://bevyengine.org/) game engine
- Assets, dialog, and sound effects were generated with AI assistance
- AI was used as a design and implementation partner throughout the jam
- The `wave.rs` module was written entirely by AI based on a design planned and reviewed by me (including discussions of best practices and iterative refinement)

## License

If not mentioned below, the project is dual-licensed under either of:

- [Apache License, Version 2.0](LICENSE-Apache-2.0) or <http://www.apache.org/licenses/LICENSE-2.0>
- [MIT License](LICENSE-MIT) or <http://opensource.org/licenses/MIT>
- [CC0-1.0](LICENSE-CC0-1.0) or <https://creativecommons.org/publicdomain/zero/1.0/legalcode>

at your option.

Additional third-party licenses: None