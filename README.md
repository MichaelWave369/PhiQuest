# Φ PhiQuest

**The Infinite Adventure Engine**

PhiQuest is an open, local-first interactive fiction project. Its design separates authoritative game mechanics from optional generative narration.

## Play the prototype

Install stable Rust and run:

```sh
cargo run
cargo test
```

The original starter adventure, **The Janitor Protocol**, takes place on Waste Disposal Deck 369. Find the equipment needed to restore power and escape. Type `help` for commands, `look` for the room, `inventory` for items, `score` for progress, or `restart` after a ridiculous mishap.

## Current scope

- Deterministic room navigation, item acquisition, puzzle prerequisites, scoring, and win/death/restart states.
- Dependency-free terminal interface.
- Tests for completion, invalid actions, duplicate items, prerequisites, and restart.

## Roadmap (not implemented)

1. Versioned JSON adventure packs, validation, reachability checks, and durable local saves.
2. Narrator adapter with structured action proposals, validation, and deterministic fallback.
3. Optional Ollama and PhiBuddy integration, with PhiMemory9 evaluated for campaign memory.
4. React/Tauri desktop interface, accessibility, authoring tools, and original adventure packs.

The model may propose narration or actions; only validated engine commands change world state. Model output and imported content are untrusted. No required cloud accounts, fees, or proprietary game assets.

The initial campaign is original fiction, inspired by the broad traditions of comedic text adventures.
