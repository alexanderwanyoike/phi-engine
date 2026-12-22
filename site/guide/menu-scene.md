---
title: Make a menu scene
---

# Make a menu scene

A menu scene is a normal scene with a menu. Lampwarden starts in its title scene. Start goes to the game scene, and the pause menu and the result screens go back to the title.

The code on this page is the code of the game in `examples/lampwarden`. CI runs this game and changes its scenes, so the code is always correct for this version of Phi.

## Start in the menu scene

In `phi.toml`, `entry_scene` is the scene where the game starts. In Lampwarden, it is `scenes/title.scn`.

The title scene has a camera, lights and a small part of the courtyard as its background. A 2D or 3D background is optional. The last entity, `Title`, has the `TitleMenu` component.

Keep the paths of the scenes in one file, so that each menu uses the same path:

<<< ../../examples/lampwarden/scripts/scenePaths.ts

## Make the menu

<<< ../../examples/lampwarden/scripts/TitleMenu.ts

- `Scene.change()` in `phi-engine/scene` changes the scene. The path is a relative path in the project. Its type, `ScenePath`, has only the scene files of `phi-names.d.ts`, so a wrong path is a TypeScript error.
- `Game.canQuit` is true only where the game can close its window, as on the desktop. A page cannot close its tab, so the web build has no Quit button.
- The title uses the same panel and settings as the pause menu. See [Add a pause menu](./pause-menu).
- The name of the game is in its own bloom layer, so it glows above the 3D background. See [Use your own fonts](./fonts).

## What a scene change does

The scene changes at the start of the next frame:

1. Each component of the old scene gets `onDestroy()` one time.
2. Phi removes all entities and all interface elements.
3. Phi loads the new scene. Its components start in the same frame, so the first frame shows the new menu or HUD.

The text scale of the player, the input map and the sounds stay, so a music track can play on in the new scene. See [Add music and sound effects](./audio). The state of the components goes, so keep the state that must stay in a scene file or in the settings. A pause of the game ends.

The scenes of a project are the `.scn` files in the folder of the entry scene. `phi build --web` puts all of them in the web build. Phi does not read the old `.scene.json` extension. If the folder has a `.scene.json` file, or `entry_scene` in `phi.toml` ends in `.scene.json`, `phi` stops with an error that tells you to rename it to `.scn`.

## Do it in your project

1. Make a scene file for the menu next to your game scene, such as `scenes/title.scn`. Give one entity your menu component.
2. Set `entry_scene` in `phi.toml` to the menu scene.
3. Run `phi types` to add the menu path to `phi-names.d.ts`.
4. In the menu component, call `Scene.change()` with the path of your game scene.
5. Run the game. Select Start, and the game scene starts.
