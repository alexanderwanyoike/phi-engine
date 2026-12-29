---
title: Let TypeScript check your names
---

# Let TypeScript check your names

Your scripts use names from other files. `Input.action('jump', …)` uses the action `jump` of `phi.toml`, and `Audio.play()` uses the path of a sound file. With a misspelt action name, a game still starts, but the button does nothing. Phi gives all these names to TypeScript, so your editor shows a wrong name while you type it.

This page starts with the 3D template. A 2D game uses the same names and the same questions.

The code on this page is the code of the project in `tests/guides/typed-names`. CI checks its types and plays it.

## Before you start

[Install Phi](/guide#install-phi) and the tools that it needs. Then make a project from the 3D template:

```sh
phi new my-game --template 3d
cd my-game
yarn install
phi run .
```

Move with WASD and jump with Space. Close the game before you type the next command, or use a second terminal. Then open the `my-game` folder in an editor that knows TypeScript, such as VS Code.

## Find the names file

`phi new` made a file with the name `phi-names.d.ts` in the project folder. It has the names that your scripts can use. You use these names first:

| Names              | Where they come from                   | Where a script uses them              |
| ------------------ | -------------------------------------- | ------------------------------------- |
| `actions`          | `[input.actions]` in `phi.toml`        | `Input.action()`                      |
| `axes`             | `[input.axes]` in `phi.toml`           | `Input.axis()`                        |
| `sounds`, `images` | the sound and image files in `assets/` | `Audio.play()`, the image of a sprite |

The `actions` list also has the actions of the engine, such as `pause` and `ui_accept`. Do not change this file by hand. Phi writes it again when your project changes.

## Make a mistake

Open `scripts/PlayerController.ts` and find the first line with `'jump'`. Change it to `'jmup'`:

<<< ../../tests/guides/typed-names/scripts/WrongName.ts#wrong-name

The editor puts a red line below `'jmup'`. Put the mouse pointer on it to read the message:

```text
Argument of type '"jmup"' is not
assignable to parameter of type
'"jump" | "pause" | "ui_accept" |
"ui_back" | "ui_down" | "ui_left" |
"ui_right" | "ui_up"'.
```

The message gives your name first, and then each name that is correct. Here, the correct name is `jump`. Change it back, and the red line goes away.

You can also let the editor write the name. Put the cursor between the quotes and open the list of suggestions, with Ctrl+Space in VS Code. The list has only the names that are correct there.

`phi run` does not check the types, so it starts a game that has a wrong name. To check all scripts at the same time, run this command:

```sh
yarn typecheck
```

## Add a name

A name can also be wrong because it is not in the project yet. Give the player a sprint. In `scripts/PlayerController.ts`, add a field below `speed`:

<<< ../../tests/guides/typed-names/scripts/PlayerController.ts#sprint-speed

Then change the line that moves the player:

<<< ../../tests/guides/typed-names/scripts/PlayerController.ts#sprint

The editor shows an error for `'sprint'`, because `phi.toml` has no action with this name. Add the `sprint` line to the `[input.actions]` table:

<<< ../../tests/guides/typed-names/phi.toml#actions{toml}

Then write the names file again:

```sh
phi types
```

The error goes away. While `phi run` runs, it writes the names file for you when you save `phi.toml`. The game reads its actions only at the start, so start it again. Then hold Shift to sprint.

If the editor shows an error for each name, and the message ends with `parameter of type 'never'`, the project has no names file. Run `phi types`.

## Ask about a button

`Input.action()` takes the name of an action and a question. The questions are in `Press`. Select the question that fits your rule:

| Question                    | Use it to                                            |
| --------------------------- | ---------------------------------------------------- |
| `Press.IsDown`              | sprint while the button is down                      |
| `Press.WasPressed`          | fire one shot for each press                         |
| `Press.WasReleased`         | let an arrow fly when the player lets the button go  |
| `Press.HeldTime`            | fill a bar with the seconds that the button is down  |
| `Press.HeldFor(1)`          | skip a scene after the button is down for one second |
| `Press.PressedWithin(0.12)` | jump on the landing after a press in the air         |

`Press.HeldTime` gives a number. The other questions give true or false. TypeScript knows this too, so you cannot put the answer of `Press.HeldTime` in a `boolean` field.

Ask questions for game rules in `onFixedUpdate()`. [Input in Each Phase](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#input-in-each-phase) tells how each question works in `onUpdate()` and `onFixedUpdate()`. For a keyboard key with no action, such as a debug key, `Input.key(Key.F, Press.WasPressed)` takes the same questions. The [SDK overview](../sdk) lists the other input calls.

## Jump a little early

Players often press jump a moment before the landing. With `Press.WasPressed` only, the game loses this press, because the player is still in the air. A **jump buffer** remembers the press for a short time, and the player jumps on the landing.

The template already has a jump buffer. This is its jump in `onFixedUpdate()`:

<<< ../../tests/guides/typed-names/scripts/PlayerController.ts#jump-buffer

- `Press.PressedWithin(0.12)` is true if the last press was at most 0.12 seconds ago. The player can let the button go before the landing.
- The code asks this question only when the next position is on the floor. In the air, the press waits.
- `jumpUsed` makes sure that one press gives only one jump. A new press sets it to `false` again.

To feel the difference, change `Press.PressedWithin(0.12)` to `Press.WasPressed` and run the game. Press Space just before each landing, and the player often stays on the floor. Then change it back. A longer time, such as 0.2, makes the jump easier.

In a game with a character body, ask the same question when `isOnFloor()` is true. [A game from the side](./2d-physics#a-game-from-the-side) has such a player in 2D.

## Find the other names

`phi-names.d.ts` has more lists. You need them when you use that part of Phi:

| Names                             | Where they come from                      | Guide                                                                  |
| --------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------- |
| Scenes                            | the folder of the start scene             | [Make a menu scene](./menu-scene)                                      |
| Prefabs                           | `prefabs/`                                | [Add 2D physics](./2d-physics)                                         |
| Collision layers                  | `[physics]` in `phi.toml`                 | [Add 2D physics](./2d-physics#layers-and-masks)                        |
| Models, and their clips and bones | the model files in `assets/`              | [Animate a 3D character](./animated-characters)                        |
| Markers                           | the scene and prefab files                | [Time events to animation frames](./animation-markers)                 |
| Effects and their emitters        | the `.vfx` files in `assets/`             | [Add particle effects](./particles)                                    |
| Materials and cube maps           | the `.mat` and `.ktx2` files in `assets/` | [Add skies and materials](./skies-and-materials)                       |
| Fonts                             | `[ui] fonts` in `phi.toml`                | [Use your own fonts](./fonts)                                          |
| Audio buses                       | `[audio.buses]` in `phi.toml`             | [Add music and sound effects](./audio)                                 |
| Render textures and view layers   | `phi.toml`                                | [Run and change a game](/guide#render-texture-and-view-layer-settings) |

[The Names of the Game](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#the-names-of-the-game) has the full rules.

## Before you share the game

- Commit `phi-names.d.ts` with your scripts. Then the type check also works on a computer that has no Phi.
- Run `phi types --check` to see if the file is up to date. It changes nothing. `phi build --web` does the same check, and it stops if the file is old or missing.
