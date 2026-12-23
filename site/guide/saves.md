---
title: Save the progress of the player
---

# Save the progress of the player

A `SaveFile` keeps data between two starts of a game, such as the best score or the levels that are open. On the desktop, the data is in the folder of the user. In a browser, it is in the storage of the page.

The code on this page is the code of the 2D game in `examples/neon_survivors` and of a 3D test project. CI runs both, so the code is always correct for this version of Phi.

## Keep the best score of a 2D game

Neon Survivors keeps its best score in one module:

<<< ../../examples/neon_survivors/scripts/bestScore.ts

- `define()` gives the save its name, the version of its data and its defaults. TypeScript finds the type of the data from the defaults.
- `load()` gives the data, or the defaults when there is no save.
- `save()` replaces the data. The next `load()` gives the new data at once, and Phi writes the file in the background.

`PlayerController` calls `reportScore()` at each level up, and when the shield is empty, before it halves the score:

<<< ../../examples/neon_survivors/scripts/PlayerController.ts#shield-empty

A player can close the game at any time, so save at clear moments of the game, and not only at the end. Here, a player who never loses the shield still keeps the score of the last level up.

`PlayerHud` shows the record with `Best ${bestScore()}`.

![The Neon Survivors HUD with the best score below the score](/guide/saves-neon-survivors.webp)

## Keep the levels of a 3D game

A level game saves the highest level that is open. In version 1 of this game, the field had the name `level`. The upgrade step 2 gives an old save its new form, so the player keeps the progress:

<<< ../../crates/phi_engine/tests/fixtures/script_saves/scripts/guide/levelsFile.ts

The goal of a level is an entity with a sensor. It opens the next level when the player enters it:

<<< ../../crates/phi_engine/tests/fixtures/script_saves/scripts/guide/LevelGoal.ts

When you change the form of the data again, set `version` to 3 and add step 3. Keep step 2 for the players with a very old save.

## Keep the data of more than one player

`LevelsFile` is the slot `main`. `slot()` gives a different slot of the same save, with data of its own. This list shows the level of each player:

<<< ../../crates/phi_engine/tests/fixtures/script_saves/scripts/guide/ProfileList.ts

To save for one of these players, use the same slot, such as `LevelsFile.slot('pip').save({ highestLevel: 2 })`.

## Know the rules

- **Give each game a name of its own.** The `name` in the `[project]` table of `phi.toml` names the folder with the saves. Two games with the same name use the same saves. If you change the name, the game does not find its old saves.
- **A save is plain text.** It is a JSON file, or a text in the storage of the page. A player can read it and change it, so do not put a password in it, and do not trust a score in it.
- **A damaged save does not stop the game.** On the desktop, Phi uses the backup of the save. If there is no good backup, or in a browser, `load()` gives the defaults, and the state is `recovered`, as in the list of players. The next save keeps the damaged file with a `.bad` name.
- **Load and save only in a game step.** This is a hook such as `onStart()`, or a callback that Phi calls. A game that closes does not call `onDestroy()`, so do not save there.

[Save the data of the player](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/SCRIPTING.md#save-the-data-of-the-player) has all the members, the states, and the rules for names and data.

## Do it in your project

1. Make a module with `SaveFile.define()`, a version of 1 and the defaults.
2. Call `load()` where the game shows or uses the data, and `save()` at clear moments, such as the end of a level.
3. Run the game, make some progress, close the game and start it again. The progress is still there.
4. To test with no change to your own saves, run `phi run <project> --saves <dir>` with an empty folder.
