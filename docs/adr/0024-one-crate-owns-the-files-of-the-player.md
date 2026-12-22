# ADR 0024: One crate owns the files of the player

- **Status**: Accepted
- **Date**: 2026-12-22

## Context

A game needs to keep data between two launches: save files, and later the settings of the player. Scripts, agents and the engine all read and write this data, on the desktop and in a browser. Before this decision, `phi_engine` read one settings file and wrote nothing.

A player must not lose progress. A test or an agent must not read or change the real files of the player.

## Decision

A new crate, `phi_storage`, owns all files of the player. `Storage` keeps the save slots and the settings file of one game. `phi_engine` knows the form of the settings, and the store gets a function that checks it. The crate also keeps the saves of a web build. It depends on no crate that draws, plays sound or runs scripts, so `phi_script`, `phi_rpc` and `phi_engine` can all use it.

- **Memory is the default.** `StorageTarget::Memory` writes no file. A caller must ask for real folders, and gives them.
- **Rust owns the bytes and the script owns the meaning.** A save file is JSON with the version of its form (`phi_save`), the version of the game data (`version`) and the data. Rust checks this envelope and does not change the text of the data. The steps that upgrade old data run in TypeScript, because only the game knows its data.
- **Phi writes only what it can read.** The parse that opens a save at the next start (`phi_json::parse`) checks the complete file before the write.
- **Phi never writes over data that it cannot use.** It keeps a damaged file with a new name. It refuses a save over a file from a newer version, a file that it cannot read, and a file that it did not read at the start of the game. If Phi cannot list a folder of saves, it does not know which data is there, so it refuses each write and each delete in that folder.
- **A save does not stop the game and a crash does not lose it.** On the desktop, a thread writes a temporary file and syncs it. Then it renames the old save to the backup and the new file to its place.
- **A page uses `localStorage`.** One key has one slot, and the name of the game is in the key. The browser replaces a value completely or not at all, so a page needs no thread and no backup. The other rules are the same as for the files. If the browser blocks the storage, the game runs and each save tells the reason.
- **The confirm timer of a display change is not in this crate and not in a script.** `DisplayControl` of `phi_render` has it, because a script error or a pause must not stop the return to the old mode.

## Consequences

One place has the rules for names, versions and sizes, and the scripts and the tools get the same errors. The files are plain text that a person can read, compare and correct. A save is not secret and has no protection against a player who changes it.

`Storage` reads all slots at the start of the game. Thus `load()` in a script needs no wait, and one slot has at most 1 MiB of JSON. A game that needs large or binary saves needs a different design.

Rejected options:

- `bevy_pkv` and `bevy_settings`. Both need Bevy.
- IndexedDB in a browser. It is asynchronous, so `load()` could not be a simple call.
- Upgrade steps in Rust, or a schema file for saves. A game developer writes TypeScript, and a schema is a new format for a small gain.
- A registry where each plugin adds its own file or table. One typed place shows the complete data.

## Sources

- [bevy_pkv](https://github.com/johanhelsing/bevy_pkv) and [Bevy `bevy_settings`](https://github.com/bevyengine/bevy/tree/v0.19.0/crates/bevy_settings)
- Player settings HLDD, in the Phi Project in Notion
