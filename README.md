# mechanicsforge

The rules of our games, kept apart from any one game. Rules are **data** (packs of numbers) plus small Rust crates that apply them. A game reads a pack and asks the crate; it holds no rule numbers of its own.

## What is here

| | |
| --- | --- |
| `packs/melee/melee.toml` | Every number of a close fight: swing timing, guards, breath, reach, ability scores, weapons |
| `crates/mechanicsforge-melee` | Applies them. No engine, no clock and no random numbers of its own |

You can try these rules in a browser before a game uses them: the playable page is in [code-characters](https://github.com/Grimmethy/code-characters).

## The fight in short

- The swing decides **whether it touches**; a d20 decides **whether it lands clean**. A touch always costs at least 1.
- Swings come from the right, the left or overhead. The matching guard stops any of them, however heavy.
- A guard put up just before the blow **parries**: the attacker is open, and the next swing at them rolls two dice.
- Swinging, dodging and kicking cost breath. A guard holds even without it.
- The more perceptive you are, the further away you can read an attack.

```rust
let rules = mechanicsforge_melee::Rules::from_toml(&text)?;
let hooble = rules.fighter("gnome", "tulip", 13).unwrap();
let blow = rules.attack(&hooble, 15, false, 1.0, &mut |sides| my_dice(sides));
```

## Tests

`cargo test`. `tests/answers.txt` holds 386 answers recorded from the playable page, and the crate must give the same ones.

## Next

A schema crate, a checker for packs, and more packs. This crate and its pack are the first piece.

## Licence

Code: MIT or Apache-2.0, your choice. Each pack names its own licence.

This work includes material taken from the System Reference Document 5.1 ("SRD 5.1") by Wizards of the Coast LLC and available at https://dnd.wizards.com/resources/systems-reference-document. The SRD 5.1 is licensed under the Creative Commons Attribution 4.0 International License available at https://creativecommons.org/licenses/by/4.0/legalcode.
