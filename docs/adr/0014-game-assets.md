# ADR 0014: Game assets use one project store

- **Status**: Accepted
- **Date**: 2026-12-08

## Context

Games need images, sounds and models from project files on the desktop and in a browser.
The same file can be used by many entities.
A replay must give the same fixed steps on both targets.

The owner approved the [Game assets HLDD](https://app.notion.com/p/430b86307d1c8184a596eb52c431e4ab).

## Decision

1. **One asset crate.** `phi_asset` depends on `phi_core` only. It contains the asset store, the file reader interface and the loader interface. Sound loaders belong to `phi_audio`. Image and model loaders belong to `phi_scene`. The asset server selects the loader by file extension. The desktop reader uses one worker thread. The browser reader uses Fetch.
2. **One typed handle for each path.** A handle is a copyable `u32` with a type marker. Each path and labelled part has its own handle. A reload changes the data and its version, not the handle. Handles do not count users. Assets stay in the store until the game ends. Scenes and prefabs store paths, not handles or binary data.
3. **Held and free loads.** The entry scene waits for its assets. A scene change or an explicit preload holds the game until each asset is ready or failed. During a hold, the fixed steps and game time stop. The interface and the update stage continue. A free load does not stop the simulation. It is for output such as an image or a sound that a script names at run time.
4. **Ship the whole assets folder.** The web build copies all non-hidden files in `assets/` to `game/assets/` and lists them in `files.json`. The browser fetches each file when the game requests it. The desktop reads the same project path. There is no import step or metadata file.

The store uses the pattern of [Bevy AssetServer](https://docs.rs/bevy_asset/latest/bevy_asset/struct.AssetServer.html) and its typed handles.
The image, sound and model formats follow the HLDD.

## Alternatives

| Alternative | Reason not to use it |
| --- | --- |
| Load assets in each renderer or script runtime | Each subsystem would read the same files. The simulation could depend on the output device. |
| Count handle users and remove unused assets | The feature does not need asset removal during a game. |
| Start the scene before all assets are ready | Fixed-step results could differ between a fast desktop and a slower browser. |
| Ship only files found in scenes or script string literals | The list would miss paths that scripts make at run time. |
| Import files into a new format | The approved formats can be read directly. An import step adds more files and tools. |

## Consequences

- Each asset has one shared source of data and can have separate copies in each renderer.
- A failed reload keeps the previous data and reports the error with the path.
- Held loads can increase loading time. A failed file ends the hold and reports its error.
- Unused web assets take space on the host. They do not need a download.
- A long-running game can keep assets that it no longer uses. Asset removal is out of scope.
