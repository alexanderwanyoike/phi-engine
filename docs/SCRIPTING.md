# TypeScript Component Scripting (`sdk/` & `phi_script`)

Phi Engine uses an **object-oriented Component model** similar to Unity (`MonoBehaviour`) and Godot node scripts. Games do not need a Rust crate: every game is a project folder containing `phi.toml`, `scenes/*.scn`, and TypeScript component classes under `scripts/`.

Each new or changed name of the public script API follows the [script API style guide](API_STYLE.md). The cards of the "Scripts that TypeScript checks" feature move the current API to it.

## Lifecycle Execution Order

| Stage | Frequency | Component Hook | Typical Responsibility |
| :--- | :--- | :--- | :--- |
| `Startup` / spawn | Once per component | `onStart()` | Initial state, spawning starting entities |
| `FixedUpdate` | Fixed 60 Hz (`dt = 1/60`), never while paused | `onFixedUpdate(dt)` | Movement, gravity, collisions, physics |
| `FixedPostUpdate` | After a fixed physics step with trigger or contact events | `onTriggerEnter(other)`, `onTriggerExit(other)`, `onContactEnter(other)`, `onContactExit(other)` | React to sensors and hits |
| `FixedLast` | After the physics step of a fixed step whose clips passed animation markers | `Animator.onMarker(name, callback)` callbacks | Footsteps, hits, sounds at a clip time |
| `Update` | Every rendered frame. While paused, only on components with `runsWhenPaused` | `onUpdate(dt)` | Camera smoothing, animations, hit-flash, HUD, menus |
| Despawn | Once at removal, also at the end of a scene | `onDestroy()` | Death bursts, dropping loot, cleanup |

Each hook is optional. `Component` has no body for the hooks, so a class that extends `Component` directly must not call a hook on `super`.

At the start of each fixed or frame update phase, Phi takes one list of the entities and their components. Each new component on the list gets `onStart()` once, before its first `onFixedUpdate()` or `onUpdate()`. A component that a script adds during a start hook, an update hook or an interface callback waits for the next phase. A destroy hook that runs during synchronization, before the start hooks, can add a component to the current list. The order of the entities does not change these rules.

`entity.destroy()` sends one `despawn` command. Rust removes the entity and its descendants with `phi_scene::despawn_tree`. Each entity that Rust removes leaves the script copy, including entities that scripts spawned.

### Entity Trees

`entity.parent` gives the parent, or `null` for a root. `entity.children` is a read-only list of the direct children in the script tree. The script keeps the order of accepted children and adds new children to the end. `findChild(name)` searches descendants in depth-first child order and gives `null` when no name matches. Each script can read the tree in `onStart()`.

```ts
import { Component } from 'phi-engine/scene';

export class AimTurret extends Component {
  override onStart(): void {
    const pivot = this.entity.findChild('gun-pivot');
    if (pivot) pivot.transform2d.rotation = Math.PI / 2;
  }
}
```

Use scalar fields or vectors for the position and scale in a blueprint, transform constructor or prefab override. For example, `transform3d: { position: new Vector3(3, 4, 5), scale: new Vector3(2, 2, 2) }`. Use `Vector2` for 2D. Do not give both a vector and its scalar fields for the same position or scale. Invalid options throw an error.

A blueprint can give an entity a `parent` and a list of `children`. The runtime checks every transform before it adds the tree. An invalid child transform does not add the parent. If a child has another invalid value, such as an unknown mesh shape, `spawn()` throws an error. Then neither the scripts nor Rust get a part of the tree. `spawnPrefab()` has the same rule. A prop setter of a component in the tree can spawn an entity. That entity stays, unless its parent is in the refused tree or is also removed. The runtime adds a valid tree at once. The transforms of each child are local to its parent. A new child gets its world transform from Rust in the next phase.

Use `entity.setParent(parent)` to keep its world transform. Give `{ keepWorldTransform: false }` to keep its local transform. A parent of `null` makes the entity a root. The script links change at once. A rejected Rust command restores the last accepted link and child order in the next phase. When another tool changes a parent, the scripts get the new links and the child order of Rust by the next phase (see "Changes from Other Tools").

```ts
import { Component } from 'phi-engine/scene';

export class CarryMarker extends Component {
  override onStart(): void {
    const rig = this.scene.spawn({
      parent: this.entity,
      children: [{ name: 'marker', transform3d: { y: 1 } }],
    });
    rig.findChild('marker')?.setParent(this.entity, { keepWorldTransform: false });
    rig.destroy();
  }
}
```

`entity.destroy()` removes the tree. Each descendant gets `onDestroy()` before its parent. If a parent change of a script is pending in this phase, the runtime waits for Rust to confirm which entities it removed before it runs the hooks. This rule also applies when another tool removes an entity. If a hook throws, the other destroy hooks and scripts continue. The entity is removed, and Phi reports the component name and error in the log. For a registered component it reports its registered name. The browser reports it in the console without stopping the game. If a later script throws in the same phase, Phi includes the cleanup error in that exception report.

### Hide a Tree

Set `entity.visible` to `false` to take the entity and all the entities below it out of the picture. The scripts, the physics, the animation and the sound of the tree go on. `entity.isVisibleInTree` is `false` when the entity or an entity above it has `visible = false`. It reads the script tree, so it shows a write or a `setParent` of the same phase at once, and a parent change of another tool by the next phase. A child of a hidden entity keeps its own `visible`, and it cannot show itself.

```ts
import { Component } from 'phi-engine/scene';

export class LampSwitch extends Component {
  toggle(): void {
    const lamp = this.entity.findChild('lamp');
    if (lamp) lamp.visible = !lamp.visible;
  }
}
```

A blueprint of `scene.spawn()` and the options of `scene.spawnPrefab()` also accept `visible`. With no `visible` option, a prefab keeps `hidden` of its file. `visible` of `Sprite2D` and `Mesh3D` is a different value. It hides only that shape, and it does not change `isVisibleInTree`.

A value that is not `true` or `false` throws a `TypeError`. A write to an entity that is gone throws an error, as `setParent` does. A read of `visible` of such an entity gives its last value. Do not use `isVisibleInTree` of it, because it has no parent.

In Rust, `visible = false` adds the `Hidden` component, and `true` removes it (see [Hidden trees](RENDERING.md#hidden-trees)). The scripts also see a change from `scene.update` or from Rust code (see [Changes from Other Tools](#changes-from-other-tools)).

### Spawn a Prefab

Use `scene.spawnPrefab(path, options)` to place a prefab from the project. It gives the root entity. The root, its descendants and their script components are ready to read in the same phase.

```ts
import { Component } from 'phi-engine/scene';

export class RoomBuilder extends Component {
  override onStart(): void {
    const room = this.scene.spawnPrefab('prefabs/room.pfb', {
      name: 'room-1',
      parent: this.entity,
      transform3d: { x: 4 },
    });
    const marker = room.findChild('marker');
    if (marker) marker.transform3d.y = 2;
  }
}
```

`PrefabSpawnOptions` accepts `name`, `tag`, `visible`, `parent`, `transform2d` and `transform3d`. The transform options replace only the given fields on the root and are local to the parent. Invalid transform values throw an error before the runtime makes the instance. A new child gets its world transform from Rust in the next phase. Each instance has its own component properties.

Run `phi types` after adding or removing a prefab file. The generated `PrefabPath` type accepts only prefab paths in the project. An unknown path from runtime data throws an error at the call.

Preload a prefab with models or images before the script needs it. If a model is not ready or an image has not completed its load, `spawnPrefab()` gives an error with the preload call. A failed image does not prevent placement, but the sprite cannot draw that image. After a successful hold, the next script step can read the full imported tree.

```ts
import { Assets } from 'phi-engine/assets';
import { Component } from 'phi-engine/scene';

export class ModelRoomBuilder extends Component {
  private spawned = false;

  override onStart(): void {
    Assets.preload(['prefabs/model-room.pfb']);
  }

  override onFixedUpdate(): void {
    if (this.spawned) return;
    const load = Assets.state('prefabs/model-room.pfb');
    if (load.state === 'failed') throw new Error(`The room did not load: ${load.reason}`);
    if (load.state !== 'ready') return;
    const room = this.scene.spawnPrefab('prefabs/model-room.pfb');
    const body = room.findChild('body');
    if (body) body.transform3d.y = 2;
    this.spawned = true;
  }
}
```

### Read and Set World Transforms

Use `entity.worldTransform2d` or `entity.worldTransform3d` for a read-only position, rotation and scale. The 2D result also gives `z`. The 3D rotation is a `Quaternion`.

Rust calculates a child's world transform at the start of each script phase. If a script moves a parent in that phase, the next phase shows the child's new world transform. A root shows its current local transform immediately.

`setWorldPosition2d(position)` and `setWorldPosition3d(position)` ask Rust to move the entity. Rust applies the move after the local changes from that phase. The new local and world positions are available in the next fixed update or update. Each method and getter throws an error with the entity name when it has no transform of that kind.

```ts
import { Vector3 } from 'phi-engine/math';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class PlaceMarker extends Component {
  override onStart(): void {
    const marker = this.entity.findChild('marker');
    marker?.setWorldPosition3d(new Vector3(4, 0, 2));
  }

  override onUpdate(): void {
    const marker = this.entity.findChild('marker');
    if (marker) Camera.set3D(new Vector3(8, 5, 8), marker.worldTransform3d.position);
  }
}
```

### Local Transforms

Each entity has its own `transform2d` and `transform3d`. If you set the transform of an entity to the transform of another entity, the entity gets a copy of the values of that transform. A later change to one transform does not move the other entity. To make one entity follow another, make it a child of the other entity (see [Entity Trees](#entity-trees)), or copy the values in each frame. If you set a transform to `null` or `undefined`, the setter throws a `TypeError`.

The values of a transform are getters and setters on its class, so spread, `Object.assign` and `JSON.stringify` copy none of them. To copy a transform, give it to the constructor:

```ts
const copy = new Transform3D(leader.transform3d);
```

### Input in Each Phase

A stick gives a positive Y value when the player pushes it up. To invert only the analog part of an axis in `phi.toml`, set `invert_gamepad_axis = true`. For example, a game that moves forward along negative Z can use:

```toml
[input.axes.move_z]
positive = [{ device = "key", code = "S" }]
negative = [{ device = "key", code = "W" }]
gamepad_axis = "LeftStickY"
invert_gamepad_axis = true
```

The default is false. The setting keeps the analog magnitude and deadzone, and does not change the digital bindings or synthetic input.

Use `Input.action(name, question)` to read an action from `phi.toml`. Use a question from `Press`. The question gives the return type.

| Question | Answer |
| :--- | :--- |
| `Press.IsDown` | True while the action is down. |
| `Press.WasPressed` | True when this phase shows the press. |
| `Press.WasReleased` | True when this phase shows the release. |
| `Press.HeldTime` | Game seconds since the press at the last fixed step. Gives zero if the action was up. |
| `Press.HeldFor(seconds)` | True if the action was down in the last fixed step and held for at least this time. |
| `Press.PressedWithin(seconds)` | True if the last press was within this time at the last fixed step. The action can be up. |

The first three questions follow the fixed steps in `onFixedUpdate()` and the frames in `onUpdate()`. Each press and release shows in one fixed step, even when a frame has two fixed steps or none.

The time questions use fixed steps in both phases. In `onUpdate()`, they give the value of the last fixed step. Ask them in `onFixedUpdate()` for game rules such as a jump buffer. Phi rounds the given seconds to whole steps. At 60 steps per second, `Press.PressedWithin(0.12)` allows seven steps. `HeldFor` and `PressedWithin` throw a `RangeError` for negative or non-finite times.

```ts
import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class Jumper extends Component {
  private vy = 0;

  override onFixedUpdate(dt: number): void {
    // The fixed steps see the press once, so the player jumps once.
    if (Input.action("jump", Press.WasPressed)) this.vy = 8;
    this.vy -= 20 * dt;
    this.transform2d.y = Math.max(0, this.transform2d.y + this.vy * dt);
  }
}
```

`Input.mouseDelta()` gives the mouse movement in pixels, with positive x to the right and positive y down. It gives the movement for the phase of the caller.

- `onUpdate()` gets the sum of the movement in this frame.
- `onFixedUpdate()` gets the sum since the last fixed step. Only the first fixed step of a frame gets its movement. A frame without a fixed step keeps its movement for the next fixed step.

Mouse movement is a distance, not a rate. Do not multiply it by `dt`. A frame that starts paused gives zero movement, as does a modal menu.

```ts
import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class MouseMover extends Component {
  override onUpdate(): void {
    const movement = Input.mouseDelta();
    this.transform2d.x += movement.x * 0.01;
    this.transform2d.y -= movement.y * 0.01;
  }
}
```

`Input.mousePosition()` gives the pointer position in the game window as a `Vector2` from -1 to 1 on each axis. The centre is (0, 0) and positive y is up.

```ts
import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class PointerReader extends Component {
  override onUpdate(): void {
    const pointer = Input.mousePosition();
    this.transform2d.x = pointer.x;
    this.transform2d.y = pointer.y;
  }
}
```

The 3D template uses the buffer to jump on the landing step. First it tests whether the next position touches the floor. It then uses `Press.PressedWithin(0.12)` to decide whether to jump.

```ts
if (Input.action("jump", Press.WasPressed)) this.jumpUsed = false;
this.vy -= gravity * dt;
const nextY = this.transform3d.y + this.vy * dt;
if (nextY <= floorHeight && !this.jumpUsed && Input.action("jump", Press.PressedWithin(0.12))) {
  this.jumpUsed = true;
  this.vy = Math.max(0, this.jumpForce - gravity * dt);
  this.transform3d.y = floorHeight + this.vy * dt;
}
```

The press is not used up by the question. The template lets the game set the jump force. A weak or short jump can end before the buffer expires. The flag `jumpUsed` prevents the same press from starting another jump.

Rust computes the button facts of each phase (`InputState::snapshot(phase)` in `phi_input`) and sends them in the `input` part of the step data:

Use `Input.setCursor(mode)` to set the cursor that the game needs. Use one of `Cursor.Free`, `Cursor.Hidden` or `Cursor.Locked`. `Cursor.Pending` is a state, not a mode.

`Input.cursor()` gives the current state. A mode request changes the state on the next script step. By default, a visible modal menu frees a locked cursor. When the menu closes, Phi requests the lock again. The state can be Pending until the host confirms the lock. The cursor mode does not change. To keep the lock in a menu, pass `{ freeInMenus: false }` to `Input.setCursor()`.

```ts
import { Cursor, Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class MouseTurn extends Component {
  override onStart(): void {
    Input.setCursor(Cursor.Locked);
  }

  override onUpdate(): void {
    if (Input.cursor() !== Cursor.Locked) return;
    this.transform2d.rotation += Input.mouseDelta().x * 0.01;
  }
}
```

A headless game needs no platform confirmation of the cursor lock. On the desktop, the window locks and hides the cursor when it has the focus. If the lock waits, a click or key press can start it. That press does not also trigger a game action. Escape or a lost focus releases the lock. The cursor stays pending until the player clicks or presses a key other than Escape. The Escape key still reaches the game and its pause action. If neither grab mode is available, the cursor is hidden and raw mouse movement still works. In a browser, `Cursor.Pending` waits for a click or key press on the canvas. The state becomes `Cursor.Locked` when the browser confirms the lock. That press does not also trigger a game action. In a browser, Escape gives the cursor back and sends one Escape tap to the game. A lost focus frees the cursor without an Escape tap.

### Gamepad vibration

`Input.vibrate(pulse)` plays a pulse on the gamepad that the player used last. A pulse has one `strength` for both motors, or a `low` and a `high` level, and a time in `seconds`. `low` is the large motor in the left grip, and `high` is the small motor in the right grip. The types refuse a pulse with a `strength` and the levels together, and in plain JavaScript such a pulse gives a `TypeError` at the call. Each level is from 0 to 1, and the time is more than 0 and at most 5 seconds. A wrong value gives a `RangeError` at the call, with a correct example, such as `Input.vibrate() needs a strength from 0 to 1, such as { strength: 0.5, seconds: 0.2 }. It got 1.5.`

```ts
import { Input, type Pulse } from "phi-engine/input";

const GLOOM_HIT: Pulse = { low: 0.9, high: 0.35, seconds: 0.25 };

Input.vibrate(GLOOM_HIT);
Input.vibrate({ strength: 0.5, seconds: 0.15 });
```

- A pulse adds to the pulses that play now. The engine adds the levels for each motor, up to 1, and then multiplies them by the strength of the player.
- `Settings.vibration` from `phi-engine/settings` is the strength of the player, from 0 to 1. A new strength changes the pulses that play now, and 0 ends them. `Settings.save()` keeps it, and `Settings.reset()` gives 1. A value outside 0 to 1 gives an error at the call.
- `Input.stopVibration()` stops all pulses.
- `Input.vibration` tells if a pulse can play: `ready`, `off` (the player set the strength to 0), `no-gamepad`, `no-motors` or `unsupported`. It has the value from the start of the script step. It differs between computers, as `Input.lastDevice` does, so use it for menus and not for game rules. A pulse where vibration is not possible does nothing and gives no error.
- The status tells only about the gamepad and the strength of the player. A pulse can also end or not play when the status is `ready`. A game pause ends the pulses from before the pause, and a pulse that a script plays during the pause plays, for example in a pause menu. When the window has no focus or a load holds the game, all pulses end and a new pulse does not play. `Input.vibration` does not show these cases.
- On the desktop, a pulse plays on gamepads on Linux and Windows, and the pulses move on with the real time. A window that never had the focus plays no pulse. When the game ends, the engine stops the motors. If the process is killed or crashes, a motor on Linux stops by itself after at most 100 ms, and a motor on Windows can stay on.
- In a browser, a pulse plays on the gamepad that the player used last, with the `dual-rumble` effect. Chrome, Edge and Safari have this effect. A browser with no vibration of a gamepad, such as Firefox, gives `unsupported`. A page that never had the focus can play a pulse, because the browser shows a gamepad to a page only after a press on it. When the page loses the focus or the game stops, the engine stops the pulses. When the player closes the tab, the browser stops them.
- A pulse starts after the script step, in the same frame. The engine keeps the last 256 pulses with their fixed step in a log, also with no gamepad, so a test or an agent can read them.
- A step that fails loses its pulses and its stops, and the pulses from before play to their end. A scene change stops all pulses after `onDestroy()` of the old scene, so call `Input.vibrate` in `onStart` to play a pulse at the start of a scene. A script reload stops all pulses. The log stays.
- A replay plays the same pulses at the same steps, because the scripts call `Input.vibrate` again.

Rust computes the button facts of each phase in `phi_input`. `InputSnapshot::of` also reads the cursor resource. The engine sends this snapshot in the `input` part of the step data:

```json
"input": {
  "step": 1204,
  "actions": {
    "jump": { "down": true, "pressed": false, "released": false, "pressed_step": 1201, "released_step": 1150 }
  },
  "keys": {
    "Space": { "down": true, "pressed": false, "released": false, "pressed_step": 1201, "released_step": 1150 }
  },
  "axes": { "move_x": 0.5 },
  "mouse_ndc": [0.1, -0.3],
  "mouse_delta": [5, -3],
  "step_mouse_delta": [0, 0],
  "cursor_mode": "locked",
  "cursor_state": "pending",
  "last_device": "keyboard"
}
```

- `step` is the number of this fixed step. In the frame phase, it is the number of the last fixed step. The first fixed step is 1.
- `down`, `pressed` and `released` follow the fixed steps in the `fixed_update` and `physics` phases, and the frames in the `update` and `end_scene` phases.
- `pressed_step` and `released_step` are the fixed steps that showed the last press and the last release, or `null`. They are the same in each phase.
- Only a button that was pressed at least once has a record. The SDK reads a missing record as up and never pressed.
- `keys` uses the names of `KeyCode` in `phi_input`, such as `Space` and `Digit1`.

### Keyboard keys

Use `Input.key(Key.F, Press.WasPressed)` to read a raw keyboard key. It takes the same questions as `Input.action`. The key state stays visible when a modal menu holds back game actions.

Use keys for debug controls and tools. Use actions for gameplay controls so they follow the bindings in `phi.toml`.

```ts
import { Input, Key, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class LogPosition extends Component {
  override onUpdate(): void {
    if (Input.key(Key.F, Press.WasPressed)) {
      const { x, y } = this.transform2d;
      this.log(`Position (${x}, ${y})`);
    }
  }
}
```

The engine gives a meaning to only these keys. A game gets all other keys, such as `=` (`Key.Plus`) and `-` (`Key.Minus`), as normal keys.

- F3 turns the stats overlay on or off (see [Frame Statistics](RENDERING.md#frame-statistics)). The game does not get F3.
- Escape is a default key of `pause` and `ui_back`. On the desktop, it also releases a locked cursor, and the game still gets Escape. In a browser, the browser releases a locked cursor, and the game gets one Escape tap for it.
- The arrow keys, Enter and Space are default keys of the UI actions (see [Buttons and Focus](#buttons-and-focus)). A game that binds these actions in `phi.toml` replaces the defaults. The game still gets each of these keys.
- Tab is not a default key of a UI action, and the page never captures Tab, so that the player can move the focus out of a page canvas.

In a browser, a press of any key also starts the audio. A press of a key other than Escape also starts a cursor lock that waits.

### Pause

The `pause` action pauses a running game and resumes a game that the game paused. Its keys are Escape and Start on a gamepad, unless the game binds `pause` in `phi.toml`. While a modal layer is visible, the `pause` action does not change the pause. Escape is also `ui_back`, so the menu decides what Escape does. Escape does not close the window. A game closes with `Game.quit()` or with the close button of the window.

`Game.pause()` and `Game.resume()` in `phi-engine/game` send a `set_paused` command. Rust applies it after the step, so `Game.paused` changes on the next step. If `onFixedUpdate()` pauses the game, the other fixed steps of that frame do not run. `Game.pauseReason` tells why the game is paused. It is `'game'` after `Game.pause()`, and `null` while the game runs.

The window host pauses the game with the reason `'focus'` when the window or the page loses the focus, or when the player cannot see it. It also releases all keys, mouse buttons and gamepad input, because the window gets no release after it loses the focus. A key or gamepad button that the player still holds when the focus comes back counts again only after a release and a new press. When the window is visible and has the focus again, the host resumes the game. It resumes only its own pause. A game that `Game.pause()` paused stays paused. If a script calls `Game.pause()` during a focus pause, the reason becomes `'game'`, and the game stays paused when the focus comes back. `Game.resume()` ends a game or focus pause. It does not end a loading pause. A game that runs with `phi run --rpc` does not pause for focus, so `phi rpc step` and agents can run it while the window is in the background. While its window is hidden, it takes no steps of its own, and `phi rpc step` still steps it.

The reason is `'loading'` while the game waits for held assets. Fixed updates and game time stop. Components with `runsWhenPaused` can still show a loading screen. The asset store resumes its own pause when all held loads end.

While the game is paused, Rust runs no `FixedUpdate` and the game time (`Time.elapsed`) does not increase. `Time.delta` still gives the frame time. `onStart()` and `onDestroy()` still run on all components. Only the components with `static runsWhenPaused = true` get `onUpdate()`, so a pause menu must set it, as this example shows. Button callbacks run on all components, also while the game is paused.

```ts
import { Game } from "phi-engine/game";
import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";
import { Button, Column, Layer, Text, Theme } from "phi-engine/ui";

export class PauseMenu extends Component {
  static runsWhenPaused = true;

  private menu!: Layer;

  override onStart(): void {
    const column = new Column({ gap: 12, padding: 32, align: "stretch", background: Theme.panel }, [
      new Text("Paused", { size: "title" }),
      new Button("Resume", () => Game.resume()),
    ]);
    if (Game.canQuit) column.add(new Button("Quit", () => Game.quit()));
    this.menu = this.ui.add(new Layer({ anchor: "center", modal: true, visible: false }, [column]));
  }

  override onUpdate(_dt: number): void {
    // While the menu is visible, it handles Escape, B and Start.
    if (this.menu.visible && (Input.action("ui_back", Press.WasPressed) || Input.action("pause", Press.WasPressed))) {
      Game.resume();
    }
    // The window host ends a focus pause by itself, so the menu shows only in a pause of the game.
    this.menu.visible = Game.pauseReason === "game";
  }
}
```

Lampwarden has a full pause menu in `PauseMenu.ts`, with Resume, Settings, Restart and Title.

`Game.quit()` sends a `quit` command, and the window closes after the frame. `Game.canQuit` is true only where the host can close the game, as in a desktop window. A page cannot close its tab, so on the web `Game.canQuit` is false, and `Game.quit()` does nothing there. Show a Quit button only when `Game.canQuit` is true.

### Scene Changes

`Scene.change(path)` in `phi-engine/scene` changes the scene. Thus a game can have a title menu scene, a game scene and other menu scenes. A menu scene is a normal scene. Its components make the menu with `phi-engine/ui`, and a 2D or 3D background is optional.

```ts
import { Component, Scene } from "phi-engine/scene";
import { Button, Column, Layer, Theme } from "phi-engine/ui";

export class TitleMenu extends Component {
  override onStart(): void {
    const column = new Column({ gap: 12, padding: 32, align: "stretch", background: Theme.panel }, [
      new Button("Start", () => Scene.change("scenes/courtyard.scn")),
    ]);
    this.ui.add(new Layer({ anchor: "center" }, [column]));
  }
}
```

- `Scene.change()` sends a `change_scene` command. Rust changes the scene at the start of the next frame, so all components finish the frame, and the player sees the full old scene in that frame. If the scripts ask for more than one scene in a frame, the last valid scene loads.
- Each component of the old scene gets `onDestroy()` once. An entity that an `onDestroy()` spawns at this time never starts. If an `onDestroy()` throws, the other components still get `onDestroy()`, and Phi reports each error with the component name. The next scene still starts. A `Scene.change()` in `onDestroy()` at this time does nothing, because the scene already changes. Then Rust removes all entities, also the entities that scripts spawned, and all interface elements. Rust loads the new scene, and the scripts get its entities in the first step of the same frame, as at the start of the game. Thus the first frame of the new scene shows the elements that its `onStart()` makes.
- A pause of the game ends. A focus pause stays, because the window host ends it when the window has the focus again.
- The path must be a relative path in the project, without `..`, to a `.scn` file. Rust checks it with the same rules as `scene.load` in RPC. A path outside the project, a path that does not end in `.scn`, or a path that has no scene, gives a script error, and the scene does not change. For a `.scene.json` path, the error tells you to rename the file to `.scn`.
- The scenes of a project are the `.scn` files in the folder of the entry scene. A scene file is JSON. `phi build --web` puts the same files in the web build. Phi does not read the old `.scene.json` extension. If the folder has a `.scene.json` file, or `entry_scene` in `phi.toml` ends in `.scene.json`, `phi` stops with an error that tells you to rename it to `.scn`.
- The entities of a prefab placement enter the scene with their root overrides. The components see the new properties when they start.
- The text scale of the player, the input map and the post-process of `phi.toml` stay. The state of the components goes. The scripts do not load again, so the values of module variables stay.
- Lampwarden starts at `scenes/title.scn`. Its `TitleMenu` starts the game scene, and the `PauseMenu` and the dawn, win and loss screens of `NightResult` go back to the title.

### File Meshes

A scene or script can give a mesh path in place of a built-in shape. The unused source is `null`. An invalid live mesh handle gives a script error. The typed `mesh` path names one glTF primitive.

```ts
import { Mesh3D } from "phi-engine/scene";

const mesh = new Mesh3D({
  mesh: "assets/models/crate.glb#Mesh0/Primitive0",
  alphaMode: "mask",
  alphaCutoff: 0.5,
  doubleSided: true,
});
mesh.alphaMode = "blend";
```

The alpha cutoff must be finite and at or above 0. A wrong value throws a RangeError at the call. An unknown shape or alpha mode, a path that does not name one glTF primitive, a `Mesh3D` with both a `shape` and a `mesh`, an option that `Mesh3D` does not know, and options that are not an object throw an error at the call. The error names the property and gives a valid example. For a misspelt option, it gives the nearest option name.

Set `unlit` to `true` to show only the base colour plus the emissive colour, with fog but no light. The default is `false`. See [Unlit surfaces](RENDERING.md#unlit-surfaces).

The five map properties take a `MaterialTexture` or `null`:

- `baseColorTexture` and `emissiveTexture`.
- `metallicRoughnessTexture`, with roughness in green and metal in blue, as in glTF.
- `occlusionTexture`, with the occlusion in red.
- `normalTexture`, a tangent space normal map with green up, as in glTF.

Set `textureMapping` to `'mesh'` (default) or `'screen'`. Set a link to `null` to remove it. A placed glTF mesh can give an image label such as `assets/models/crate.glb#Texture0`. A script can assign the link it reads. A change of `shape` or `mesh` removes all five links, the maps included, and sets mesh mapping. So set the links after the shape. A return to the old source does not restore the links.

`normalScale` scales the X and Y of the normal map. The default is 1, 0 gives no bumps, and a negative scale turns the bumps in. A value that is not finite throws a `RangeError`, such as `Mesh3D.normalScale needs a finite number, such as 1. It got NaN.` `occlusionStrength` sets how much of the occlusion map applies, from 0 to 1. The default is 1. A value outside 0 to 1 throws a `RangeError`, such as `Mesh3D.occlusionStrength needs a number from 0 to 1, such as 1. It got 1.5.` [RENDERING.md](RENDERING.md) gives the formulas of the maps.

```ts
const mesh = this.get(Mesh3D);
if (mesh) {
  mesh.normalTexture = 'assets/images/stone-normal.png';
  mesh.normalScale = 0.8;
  mesh.occlusionTexture = 'assets/images/stone-occlusion.png';
  mesh.occlusionStrength = 0.6;
}
```

A scene file can set a game material and parameter overrides for a mesh. Script changes to the mesh factors, maps or source keep those values.

```ts
import { Color } from 'phi-engine/math';
import { Component, Mesh3D } from 'phi-engine/scene';

export class PortalSurface extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) return;
    mesh.albedo = Color.Black.clone();
    mesh.emissive = Color.White.clone();
    mesh.emissiveStrength = 1;
    mesh.emissiveTexture = { renderTexture: 'portal-view' };
    mesh.textureMapping = 'screen';
    mesh.unlit = true;
  }
}
```

Models placed in a scene or prefab file give the scripts the expanded entity tree. The model root has the optional name and tag from the file.

### Play animations

A placed glTF model with a skin or a clip has an Animator on its model root. Get it with `Animator.of(model)`. Use the exact typed model path. A root without an Animator gives `null`; a different model path gives an error. Do not use `get(Animator)`.

```ts
import { Animator } from 'phi-engine/animation';
import { Component } from 'phi-engine/scene';

const model = 'assets/models/character.glb';

export class WalkAnimation extends Component {
  override onFixedUpdate(): void {
    this.entity.findChild('body')?.get(Animator.of(model))?.play('Walk', {
      loop: true,
      crossfade: 0.1,
      speed: 1.2,
    });
  }
}
```

TypeScript checks the clip name against the model given to `Animator.of()`. If `from` is set, it checks the clip name against that file instead. A variable of type `ModelPath` permits the names of all project models. `ClipName<M>` in `phi-engine/animation` gives the clip names of model path `M`. A model without clips has the type `never` for its own clips. Use `PlayOptions` for options without a source file and `PlayOptions<F>` for options with the required source file `F`.

`play(clip, options)` accepts these options:

| Option | Default | Description |
| :--- | :--- | :--- |
| `from` | The model's own file | A second loaded glTF file with matching bone name paths |
| `crossfade` | 0 | Fade time in seconds. Zero changes the clip at once |
| `speed` | 1 | The playback speed; zero holds the pose |
| `loop` | false | Wrap at the end of the clip |
| `time` | Unset | Start at a time in seconds, from zero to the clip length |

For a clip that does not loop, check `finished` or call `play()` only once. Repeated play of a clip that still plays keeps its time unless the call gives a time. It can change the speed and loop flag each fixed step. A clip that does not loop holds its end pose and reports `finished`. Play that clip again to start it at 0 seconds. A positive crossfade blends from the end pose. Speed and fade time must be finite and 0 or more. Clip time must be finite and in the range from 0 to the clip length. An incorrect value gives an error at the call. An unknown clip name or a file with no loaded data also gives an error.

Read the current state with `model`, `clip`, `clipFile`, `time`, `length`, `speed`, `loop` and `finished`. The getters read the data from the start of the current script phase. A successful `play()` updates the same local object at once. Rust advances the clock in the fixed simulation step.

The last good clips remain usable when the file reloads or a reload fails. If a requested clip is not available, the error gives the load state.

A clip can come from another model with matching bone name paths. Preload the clip file in the scene or with `Assets.preload(['assets/models/character-moves.glb'])` before play:

```ts
animator.play('Wave', { from: 'assets/models/character-moves.glb', crossfade: 0.1 });
```

### Play a clip on a part of the body

A layer plays its own clip on some bones of a model, over the clip of the base. For example, a character can aim with its upper body while its legs walk. Declare the layers next to the model path. Each layer names one bone or more. It moves these bones and all the bones below them.

```ts
// scripts/player/luko-model.ts
import { Animator } from 'phi-engine/animation';

export const Luko = Animator.of('assets/models/characters/luko.glb', {
  layers: { upperBody: { bones: ['Spine01'] } },
});
```

```ts
// scripts/player/luko-fire.ts
import { Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

import { Luko } from '@/player/luko-model';

export class LukoFire extends Component {
  override onFixedUpdate(): void {
    const upperBody = this.entity.findChild('Body')?.get(Luko)?.layer('upperBody');
    if (!upperBody) return;

    if (Input.action('fire', Press.WasPressed)) {
      upperBody.play('Fire', { crossfade: 0.05, time: 0 });
    } else if (upperBody.finished) {
      upperBody.stop({ crossfade: 0.15 });
    }
  }
}
```

The script that plays `Run` on the base does not change. It does not know about the layer.

- TypeScript checks each bone against the model. `BoneName<M>` in `phi-engine/animation` gives the bone names of model path `M` from `phi-names.d.ts`.
- `layer(name)` gives the layer. TypeScript accepts only the names of the declaration. The engine gets the declared layers in the order of the declaration, up to the layer that you ask for. The last layer is on top. Declare all the layers of a model in one `Animator.of()`, because the order of two declarations depends on which script calls `get()` first. The engine does not remove a layer, so a reload that removes or moves a layer in the declaration keeps the old order until the scene loads again.
- `play(clip, options)` on a layer has the same options and checks as `Animator.play`. The first clip of a layer fades in over the pose below by the crossfade.
- `stop({ crossfade })` fades the layer out to the pose below. The default crossfade is 0, which removes the clip at once.
- `weight` is from 0 to 1, and a new layer has a weight of 1. A weight of 0.5 gives a half mix of the layer clip and the pose below.
- `name`, `bones`, `clip`, `clipFile`, `time`, `length`, `speed`, `loop` and `finished` give the state of the layer, as on the Animator.
- A bone that the clip of a layer has no track for keeps the pose below.

These calls give an error at the call: a declaration with no bones or with an empty name, a bone that the model does not have, a weight that is not from 0 to 1, a stop crossfade below 0, and the same wrong values as `play`. Two declarations of one layer with different bones give an error in `get()`. After a script reload with other bones, the first `layer()` call gives the layer the new bones. Rust also refuses a clip with no track for the bones of the layer. That error goes to the log.

### React to animation markers

A marker is a name at a clip time, in the `animator` field of a model placement in a scene or prefab file. `onMarker(name, callback)` calls the callback in each fixed step in which the clock of a playing main clip passes the marker, on the base or on a layer.

```ts
// scripts/enemies/harrow-hooks.ts
import { Component } from 'phi-engine/scene';

import { Harrow } from '@/enemies/harrow-model';

export class HarrowHooks extends Component {
  override onStart(): void {
    const body = this.entity.findChild('Body')?.get(Harrow);
    body?.onMarker('lunge', () => this.startLunge());
    body?.onMarker('contact', (marker) => this.strike(marker.clip));
  }

  private startLunge(): void { /* set the lunge state. onFixedUpdate moves the body */ }

  private strike(clip: string): void { /* reach check and damage */ }
}
```

- The callback gets a frozen `MarkerEvent` with `name`, `clip`, `clipFile`, `layer` (the layer name, or `null` for the base), `time` in seconds and `weight`. `weight` is the clip weight times the layer weight, from 0 to 1, so a script can skip a weak step of a fading clip.
- The type of `layer` has only the layers of the `Animator.of` key, so a misspelt layer name is a TypeScript error. A layer that `animation.set_layer` or another key adds also gives events, and its name is not in that type. Do not write a switch over the declared layers that expects no other name.
- The calling component owns the callback. A second call of the same component and name replaces the callback, so a call in `onFixedUpdate()` adds no new callback in each step. The callback is removed when its component is destroyed, or when the model entity leaves the scene.
- The callbacks of one step run in the order of the events, and the callbacks of one marker in the order that they were added. A callback whose component a callback destroyed does not run. When a callback destroys the model entity, the other events of that animator do not run. A callback that a callback adds waits for the next step.
- A callback acts as a trigger hook. `moveAndSlide()` gives its error in a callback, so set a state and move in `onFixedUpdate()`. A `play()` in a callback starts its clip in the next fixed step, because the clock of this step has run. The markers that the old clip passed in this step still arrive.
- Markers that an agent sets with `animation_set_markers` fire from the next fixed step, and the scripts can listen for their names from the next step.
- A prefab that a script spawns gets its marker names in the next phase. An `onMarker` call in the hook that spawns it gives the "has no marker" error. Call it in `onStart()` of a component of the spawned entity.
- The browser script host gives the same callbacks in the same order as QuickJS on the desktop. In the `tests/web/fixtures/markers` project, a block character walks with step markers on the base and punches with a contact marker on its upper body layer. `marker_fixture.rs` checks the QuickJS callback log, and a Chrome test compares the browser log on WebGL2 and WebGPU with it.

These calls give an error at the call: an empty name, a name that the animator has no marker for (with the nearest name or the names of the animator), a call outside a component hook, and a model entity that is not alive.

TypeScript checks the marker names. `phi types` reads the markers of the model placements in all scene and prefab files. `MarkerName<M>` in `phi-engine/animation` gives the marker names of model path `M`, and `MarkerClip<M, N>` gives the clips that have the marker `N`. `onMarker` takes only the marker names of its model, and `marker.clip` has only the clips of that marker. A misspelt marker name, a clip that has no such marker, or a layer that the key does not declare is a TypeScript error. A model with no markers has the type `never` for its marker names. A JavaScript game has no names file, so `onMarker` takes any string and the check at the call applies.

```ts
const Harrow = Animator.of('assets/models/characters/harrow.glb');
const body = this.entity.findChild('Body')?.get(Harrow);
body?.onMarker('contakt', () => {}); // error: no marker 'contakt' on harrow.glb
body?.onMarker('contact', (marker) => marker.clip === 'Walk'); // error: Walk has no contact marker
```

### Attach an entity to a bone

Bones are entities in the imported model tree. An entity can use its model's bone as a parent without a new animation API. For example, for a model with a bone named `Tip` below `Root`:

```ts
const body = this.entity.findChild('body');
const tip = body?.findChild('Armature')?.findChild('Root')?.findChild('Tip');
const marker = this.entity.findChild('marker');
if (tip && marker) {
  marker.setParent(tip, { keepWorldTransform: false });
}
```

The existing local 3D transform of the marker becomes the offset in bone space. Its world transform follows the bone, with the same render interpolation. Scene and prefab files can also set `bone_attachment` on an entity node (see [Bone attachments](RENDERING.md#bone-attachments)). Do not give a file attachment a 2D transform, body or character body. When the model despawns, all its attached entities and their children also despawn.

### Control particles

An entity with a `particles` component plays an effect file (`.vfx`). Get its `Particles` with `get(Particles.of(effect))`. Use the exact typed effect path. An entity without particles gives `null`, and an entity with another effect gives an error.

```ts
import { Particles } from 'phi-engine/particles';
import { Component } from 'phi-engine/scene';

const RiftSparks = Particles.of('assets/effects/rift-sparks.vfx');

export class RiftGate extends Component {
  close(): void {
    this.get(RiftSparks)?.stop();
  }

  open(): void {
    this.get(RiftSparks)?.play();
  }
}
```

`Particles` has these members:

| Member | Description |
| :--- | :--- |
| `effect`, `playing`, `finished` | The effect path and the play state. `effect` is null for an effect that the engine did not load from a file |
| `tint` | A `Color` that multiplies each particle. Set it to change the colour of the effect |
| `play()` | Lets the emitters spawn. A finished effect starts again from the start |
| `stop()` | Stops the spawns. The live particles finish their life |
| `clear()` | Removes the live particles at once |
| `emitter(name)` | The `ParticleEmitter` with that name in the effect file |
| `reset()` | Removes the emitter values of this entity, also for emitter names that the effect does not have. Each emitter has the values of the effect file again. The live particles stay |
| `error` | The load error of the effect file, or else of the first image of the effect, in path order, that did not load, or else the first emitter patch of this entity that the effect refused at the last step, or null. A saved effect file that does not parse gives its error with the file and the JSON path. The effect plays with the last good file until a save fixes the file, and then the error clears. A missing image gives the error of the image with its path, for each entity that plays the effect, and a save of a good image clears it. Rust checks the patches at each step, so the error clears at the next step when no patch is refused. For an emitter name that the effect does not have, only `reset()` of the `Particles` clears it, because `emitter(name)` refuses the name. For a refused value of a known emitter, `reset()` of the `Particles` or of the emitter clears it, and so does a `set(patch)` that makes the values valid |

`ParticleEmitter` has `name`, `count` (the live particles) and `emitting`. Set `emitting` to start or stop one emitter. `burst(count)` spawns particles at the next step, also when the emitter does not emit. `set(patch)` changes the values of the emitter for this entity only. `reset()` gives the emitter the values of the effect file again, `emitting` too.

```ts
import { Vector3 } from 'phi-engine/math';

const WraithInk = Particles.of('assets/effects/wraith-ink.vfx');

const ink = this.get(WraithInk);
ink?.emitter('plume').set({ spreadDegrees: 6, speed: [0.1, 0.2], gravity: new Vector3(0, 1, 0) });
if (ink) ink.emitter('trail').emitting = true;
```

An `EmitterPatch` has each field of an effect file except `name` and `emitting`, in camelCase. A vector is a `Vector3` and a colour is a `Color`. The other values use the forms of the file, such as `[min, max]` for a range and `[[t, value], ...]` for a curve. A field that the patch does not give keeps its value.

The getters read the state from the start of the current script phase. A call does not change them in the same phase. Each call sends one scene command, and an agent can do the same change with the `particles.*` RPC methods.

TypeScript checks the names. `EffectPath` in `phi-engine/assets` gives the `.vfx` paths in `assets/` from `phi-names.d.ts`. `EmitterName<E>` in `phi-engine/particles` gives the emitter names of effect path `E`. `emitter(name)` takes only the emitter names of its effect, so a misspelt path or emitter name is a TypeScript error.

Each call checks its values at once. An unknown option gives the nearest name, for example `ParticleEmitter.set does not know the option 'spred'. Did you mean 'spreadDegrees'?`. A value of the wrong form gives a TypeError, and a value out of range gives a RangeError. An unknown emitter name gives an error with the nearest name. Rust checks the patch again with the rules between fields, such as `image` with `shape`. A refused command gives a script error at the next step.

#### Spawn an effect

Give `particles` in an entity blueprint to spawn an entity that plays an effect. It has the fields of the `particles` of a scene file in camelCase: `effect` (needed), `playing`, `seed`, `tint`, `despawnWhenDone` and `emitters`, with an `EmitterPatch` for each emitter name of the effect. With `despawnWhenDone: true`, the entity despawns when the effect finishes, so a hit or a death takes one call:

```ts
this.scene.spawn({
  transform2d: { x, y, z: 0.4 },
  particles: { effect: 'assets/effects/hit-burst.vfx', tint: color, despawnWhenDone: true },
});
```

An emitter patch of a spawn cannot give `emitting`. To turn an emitter on or off, use `emitter.emitting` after the spawn. The effect of a one-shot burst needs a `duration`, or it never finishes. With no `seed`, the engine gives the next seed in spawn order. The spawn call checks the fields as the other calls do. `get(Particles.of(effect))` on the new entity works at once. Its emitter names and counts come in the next phase, after the effect loads. Rust checks the emitter names and the patches against the effect file in two ways:

- When the effect is already loaded, an unknown emitter name or a patch that the effect refuses refuses the spawn. The scripts get a script error, and they get the entity as dead.
- When the effect is not loaded yet, the spawn goes through. When the effect loads, the bad patch is not used, the emitters keep the values of the file, and the error is in `error` of the `Particles` of the entity. The script phase after the load can read it. The RPC method `particles.state` (MCP `particles_get_state`) gives the same error.

To get the first behaviour every time, load the effect before the spawn, for example with an entity in the scene that uses it.

### Mesh Shadow Markers

Use `Scene.setShadowMarkers` to add or remove a mesh shadow marker during play. `true` adds the marker and `false` removes it. An omitted key keeps its value.

```ts
import { Component, Scene } from 'phi-engine/scene';

export class LampGlass extends Component {
  override onStart(): void {
    Scene.setShadowMarkers(this.entity, { notShadowCaster: true });
  }
}
```

The mesh keeps its normal lighting when it stops casting shadows. To stop it from receiving a sun shadow, set `notShadowReceiver` to `true`.

## Preload assets

`Assets.preload(paths)` holds the game until the requested files finish loading. The list can contain typed asset paths (models, images, sounds, effect files, material files and `.ktx2` cube files) and prefab paths. A prefab holds all the files that it references. An effect file (`.vfx`) holds the images that its emitters use, so the first spawn of the effect plays and draws at once. A material file (`.mat`) holds its shaders and the images of its params, so a sky material draws at once when a script sets it. A failed file ends its hold, but it is not ready until a save fixes it. So a script that waits for `isReady` also checks `Assets.state(path)` for `failed`.

Use `Assets.isReady(path)` to read the state at the start of the current script step. A preload does not change this state during the call. A game that reads `isReady` in `onFixedUpdate` for a free load can differ between targets. Use a held preload when the next fixed step needs the asset.

```ts
import { Assets } from 'phi-engine/assets';
import { Component } from 'phi-engine/scene';

export class RoomLoader extends Component {
  static override runsWhenPaused = true;

  ready = false;

  override onStart(): void {
    Assets.preload(['prefabs/room.pfb', 'assets/images/hero.png']);
  }

  override onUpdate(): void {
    this.ready = Assets.isReady('prefabs/room.pfb');
  }
}
```

The runtime receives only asset states that changed since an accepted step. A preload from a failed script step is not replayed.

To find out why a file does not become ready, use `Assets.state(path)`. It gives the state at the start of the current script step, as `isReady` does. The state is `unknown` before Phi starts to load the file, then `loading`, then `ready` or `failed`. A failed state has a `reason`, for example that the file is not in the project or is not a valid image. A prefab is `loading` until all its files are ready, also before a preload. It fails with the reason of one of its failed files. In the same way, a material file or an effect file is `loading` until its images are ready, and fails with the reason of a failed image, for example `assets/images/spark.png: the file is not in the project`. A save of a good image makes it `ready`. Until then, an image that loaded before keeps its last good version in the picture. A script that gives an image path to `Mesh3D` or to an emitter patch reads the load of that image with `Assets.state(path)`.

```ts
const load = Assets.state('prefabs/room.pfb');
if (load.state === 'failed') throw new Error(`The room did not load: ${load.reason}`);
```

## Writing a Component

Import each name from its module of the `phi-engine` package. In this repository, `yarn install` at the root links the package to `sdk/`:

| Module | Exports |
| :--- | :--- |
| `phi-engine/scene` | `Component`, `Scene`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` and their types, such as `Entity`, `EntityBlueprint`, `PrefabPath`, `PrefabSpawnOptions`, `ScenePath`, `SceneAccessor`, `SceneService` and `ShadowMarkerPatch` |
| `phi-engine/math` | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color` and the type `EulerOrder` |
| `phi-engine/game` | `Game`, `Time` and the types `PauseReason` and `GameNames` |
| `phi-engine/input` | `Input`, `Key`, `Press`, `Cursor` and the types `ActionName`, `AxisName`, `InputDevice`, `KeyName`, `PressQuestion`, `CursorMode`, `CursorState`, `Pulse` and `VibrationStatus` |
| `phi-engine/animation` | `Animator` and the types `AnimatorKey`, `AnimatorLayer`, `BoneName`, `ClipName`, `LayerOptions`, `MarkerClip`, `MarkerEvent`, `MarkerName` and `PlayOptions` |
| `phi-engine/assets` | `Assets`, `AssetsService`, `AssetPath`, `CubeMapPath`, `EffectPath`, `ImagePath`, `MaterialPath`, `MeshPath`, `ModelPath`, `SkyMaterialPath`, `SoundPath`, `TexturePath` |
| `phi-engine/audio` | `Audio`, `AudioBus`, `AudioBusName`, `AudioService`, `FadeOptions`, `PlayingSound`, `SoundOptions`, `StopOptions` |
| `phi-engine/particles` | `Particles` and the types `EmissionShape`, `EmitterName`, `EmitterPatch`, `LifeValue`, `ParticleBlend`, `ParticleBurst`, `ParticleCurve`, `ParticleDraw`, `ParticleEmitter`, `ParticleFlipbook`, `ParticleGradient`, `ParticleRange`, `ParticlesKey`, `ParticleShape` and `ParticleSpace` |
| `phi-engine/physics` | `Body2D`, `Body3D`, `Collider2D`, `Collider3D`, `CharacterBody2D`, `CharacterBody3D`, `Joint2D`, `Joint3D`, `Physics`, `Physics2D`, `PhysicsRig`, `ClothPiece` and the collision shape and layer types, including `LayerName` and `ColliderLayerOptions`, and the rig types `ClothName`, `ClothPatch`, `PhysicsRigKey`, `RagdollState`, `StartRagdollOptions` and `StopRagdollOptions` |
| `phi-engine/render` | `Camera`, `Environment`, `EnvironmentPatch`, `SkyMaterial`, `SkyLightFile`, `MaterialParams`, `MaterialParamValue`, `PostProcess`, `PostProcessPatch`, `Tonemap`, `TextureCamera2D`, `TextureCamera3D`, `ViewLayer`, `ClipPlane`, `RenderTextureName`, `ViewLayerName`, `TextureLink`, `MaterialTexture`, `CameraClear`, `Camera2DOptions`, `Camera3DOptions`, `MainCamera2D`, `MainCamera3D`, `ViewLayerSelection`, `TextureCameraOptions`, `TextureCamera2DOptions`, `TextureCamera3DOptions` |
| `phi-engine/save` | `SaveFile` and the types `SavedFields`, `SaveFileOptions`, `SaveFileService`, `SaveState` and `SaveUpgrades` |
| `phi-engine/settings` | `Settings`, `Display` and the types `SettingsSaveState`, `SettingsService`, `DisplayService`, `DisplayChange`, `DisplayMode`, `DisplayMonitor`, `DisplayPatch`, `DisplaySize`, `DisplayState`, `DisplaySupport` and `WindowMode` |
| `phi-engine/ui` | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Image`, `Spacer`, `Theme` and their types, such as `LayerOptions`, `Anchor`, `FontPath`, `TextSize` and `Viewport` |

Many constructors take an options object, such as `new Sprite2D({ ... })` or `new Bar({ ... })`. An unknown option name or `null` in place of the options throws a TypeError. The parts of a blueprint, such as `pointLight` or `body`, do the same. For an incorrect option name, the error gives the nearest correct name.

### Image sprites

A sprite uses `image` (a typed `ImagePath` or `null`), `region` (an `ImageRegion` or `null`) and `filter` (`smooth` or `pixelated`). Set the shape to `quad` for an image. A null region draws the full image. A null image draws the shape. An image is 2 units wide and high at a scale of 1. `shapeHalfSize` (default 1) sets the half size of a shape with no image at a scale of 1, so a quad or a circle with the default is also 2 units wide and high. A value that is not a finite number above 0 throws a RangeError. A sprite with an image does not use `shapeHalfSize`. Scripts made before this field drew their shapes at 0.82 of this size. Give `shapeHalfSize: 0.82` to keep that size.

An invalid image path or a path to a different file type gives an error at the assignment. A missing file with valid path syntax gives an asset load error. A script can set an image before it finishes loading. This free load does not hold the game. To change to a new region, the image must have loaded. An invalid rectangle gives a `RangeError` at the set. Clear the region before you remove the image or replace it with an image that is not ready.

The 2D template has a four-frame sheet. The script changes the region at fixed steps. Frame timing is game code.

```ts
import { Component, Sprite2D } from 'phi-engine/scene';

export class WalkCycle extends Component {
  private elapsed = 0;

  override onFixedUpdate(dt: number): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) return;
    this.elapsed += dt;
    const frame = Math.floor(this.elapsed * 8) % 4;
    sprite.region = { x: frame * 16, y: 0, width: 16, height: 24 };
  }
}
```

Give the sprite its image in the scene file so it loads before the script starts. The same data fields are available in a sprite of a `scene.spawn()` blueprint. To show a render texture, set `sprite.image = { renderTexture: 'map' }`. Set its region to `null` first. A render texture does not accept a pixel region. An image link can also be set to `null`.

The package root `phi-engine` exports nothing. ESLint refuses an import of the package root and a relative import of the `sdk/` folder. Each module has its own folder in `sdk/`, with one class in each file. The `exports` map in `sdk/package.json` lists only the `index.ts` file of each module, so the runtime in `sdk/runtime/` and the wire types stay internal.

```ts
import { Audio } from "phi-engine/audio";
import { Input, Press } from "phi-engine/input";
import { Vector3 } from "phi-engine/math";
import { Camera } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class HoverCraftController extends Component {
  public maxSpeed = 13.0;
  public jumpForce = 10.5;
  private vy = 0;

  override onFixedUpdate(dt: number): void {
    const ix = Input.axis("move_x");
    const iz = Input.axis("move_z");
    this.transform3d.translate(ix * this.maxSpeed * dt, 0, iz * this.maxSpeed * dt);

    if (this.transform3d.y <= 0.86 && Input.action("jump", Press.WasPressed)) {
      this.vy = this.jumpForce;
      Audio.play("assets/sounds/jump.wav");
    }
    this.vy -= 26.0 * dt;
    this.transform3d.y = Math.max(0.85, this.transform3d.y + this.vy * dt);
  }

  override onUpdate(_dt: number): void {
    const p = this.transform3d.position;
    Camera.set3D(new Vector3(p.x, p.y + 6.4, p.z + 11.2), p);
  }
}
```

Each service has a public TypeScript interface, such as `InputService` and `CameraService`. It contains only the members that game scripts use. TypeScript refuses calls to the methods that connect a service to the engine or update its state. The four properties of `Time` are read-only.

Game code sees only the game members of entities and components. `Entity` is an interface, so a script makes an entity only with `this.scene.spawn()`. `this.entity.destroy()` is the one way to remove an entity. `this.entity` and `this.scene` are read-only. The engine members of `Component` have symbol keys from `sdk/runtime/internal.ts`, which the package does not export. The props of `addComponent()` and of a blueprint have the type `ComponentProps`, so they cannot set `entity`, `scene` or another member of `Component`.

```ts
import { Component } from "phi-engine/scene";

export class Spark extends Component {
  public life = 0.4;

  override onFixedUpdate(dt: number): void {
    this.life -= dt;
    if (this.life <= 0) {
      this.entity.destroy();
    }
  }
}
```

`getComponent()` and `scene.findAllWith()` also accept an abstract base class, typed as `ComponentClass`. They find the components that are instances of that class. For example, Neon Survivors finds each `Hittable`.

Register all component classes in `scripts/index.ts` via `registerComponents({ ... })`, then attach them to entities in `scenes/main.scn` with exported `props` or spawn them at runtime via `this.scene.spawn({ ..., components: [{ type: MyComponent, props: { ... } }] })`. Each prop must name a declared writable field or setter of that component. An unknown field gives a script error with the scene file, entity, component, prop and a nearby field name if one exists. TypeScript removes its `private` and `protected` modifiers from the JavaScript bundle. Use an ECMAScript `#private` field to keep a value inaccessible to scene props at run time.

Props set the fields of a game component. Do not set a member that `Component` supplies, such as `entity`, `scene` or a lifecycle method. Phi rejects these keys in `addComponent()`, `scene.spawn()`, scene files and prefab files. The error gives the component name and the key. A script call error also gives the call and an example of a game-defined setting. A file error gives the entity name and the JSON path of the key. For a prefab placement without a name, it gives the prefab path.

### Named Values

`Color` has no game colours. A game gives its own colours, for example in a `palette.ts` of the game.

`phi-engine/math` has these named values: `Vector2.Zero`, `Vector2.One`, `Vector2.Right`, `Vector2.Up`, `Vector3.Zero`, `Vector3.One`, `Vector3.Up`, `Quaternion.Identity`, `Color.White` and `Color.Black`. All scripts use the same object for a named value, so the object is frozen and its type is read-only. A named value never changes:

- A write such as `Vector3.Up.y = 2` is a TypeScript error.
- At run time, a write throws a `TypeError` on the desktop and in the browser, because the scripts run in strict mode (see [The Same Game on Both Targets](#the-same-game-on-both-targets)).
- TypeScript does not check a write after you give a named value to a `Vector2`, `Vector3` or `Color` variable or argument, because `Readonly<T>` is assignable to `T`. Thus `const up: Vector3 = Vector3.Up; up.y = 2;` has no TypeScript error. Give a copy from `clone()` instead, as the example shows.

To change a value, change a copy:

```ts
import { Color, Vector3 } from "phi-engine/math";

const jump = Vector3.Up.scale(10.5); // a new Vector3
const fade = Color.White.withAlpha(0.5); // a new Color
const start = Vector3.Up.clone();
start.y = 2; // the copy changes, Vector3.Up stays (0, 1, 0)
```

`Vector3.toArray()` gives `[x, y, z]`, as `Color.toArray()` gives `[r, g, b, a]`.

### 3D Rotations

`transform3d.rotation` is a `Quaternion`. Rust, the scene files and the step data also keep a 3D rotation as a quaternion `[x, y, z, w]`. A `Quaternion` does not change. Its fields are read-only, and each method gives a new one. To turn an entity, set a new rotation or use a helper of `Transform3D`, as this component does.

```ts
import { Euler, Quaternion, Vector3 } from "phi-engine/math";
import { Component, type Entity } from "phi-engine/scene";

export class Turret extends Component {
  public target: Entity | null = null;

  override onStart(): void {
    this.transform3d.setEuler(Euler.fromDegrees(0, 90, 0)); // yaw of 90 degrees
  }

  override onUpdate(dt: number): void {
    if (this.target) {
      this.transform3d.lookAt(this.target.transform3d.position); // -Z points to the target
    } else {
      this.transform3d.rotateY(1.5 * dt); // turn around the world Y axis
    }
    const forward = this.transform3d.rotation.rotate(new Vector3(0, 0, -1));
    const tilt = Quaternion.fromAxisAngle(new Vector3(1, 0, 0), 0.2);
    const tilted = this.transform3d.rotation.multiply(tilt); // tilt first, then the rotation
    const half = Quaternion.Identity.slerp(tilted, 0.5);
    this.log(`${forward.toArray()} ${this.transform3d.euler().y} ${half.w}`);
  }
}
```

- A set of `transform3d.rotation` keeps the normalized quaternion, with a length of 1. Thus the script reads the same rotation that Rust gets. A quaternion with no length, such as `new Quaternion(0, 0, 0, 0)`, throws a `RangeError` at the set, and the entity keeps its rotation.
- Rotation helpers throw a `RangeError` for a number that is not finite, such as `NaN`. The message names the call. `quaternion.normalized()` gives the same rotation with a length of 1.
- The rotation and angle values are frozen. Set a new value to change the rotation of an entity.
- A scene file with a zero or non-finite 3D rotation reports the path of the field. Scene commands refuse such rotations before they change the entity.
- `Quaternion.fromAxisAngle(axis, angle)` turns `angle` radians around `axis`. The axis needs a length, but not a length of 1. An axis with no length throws a `RangeError`.
- `Quaternion.lookRotation(forward, up?)` turns -Z to `forward`, as Bevy and Godot do. A `forward` with no length gives -Z, and an `up` along `forward` gives another up.
- `a.multiply(b)` is the rotation `b` and then `a`. `slerp(to, t)` goes the short way. `rotate(v)` turns a `Vector3`.
- `Euler` writes and reads a rotation as three angles in radians: `x` (pitch), `y` (yaw) and `z` (roll), and an `order`. Make one with `new Euler(x, y, z, order?)` or `Euler.fromDegrees(x, y, z, order?)`. `Quaternion.fromEuler(euler)` gives its rotation, and `Euler.fromQuaternion(q, order?)` gives the angles of a rotation. `transform3d.setEuler(euler)` and `transform3d.euler()` use them.
- The order is one of the six orders of glam `EulerRot`: `XYZ`, `XZY`, `YXZ`, `YZX`, `ZXY` and `ZYX`. Each turn is around a local axis of the entity after the turns before it. The default is `YXZ` (yaw, then pitch, then roll), as in Godot 4.
- Near a pitch of 90 degrees in the default order, the yaw and the roll turn around the same axis. Then `Euler.fromQuaternion()` gives all of that turn to the yaw and a roll of 0, as glam does. The angles give the same rotation, but they can be different from the angles that you set.
- Phi 0.5.0 and older gave `rotX`, `rotY` and `rotZ` in the `XYZ` order. A script that kept those angles gives `new Euler(rotX, rotY, rotZ, "XYZ")`.
- `transform2d.rotation` stays one angle in radians. Two angles can give the same direction, and physics gives a 2D body that turns an angle from -pi to pi. So compare two angles by their difference, for example `Math.cos(a - b) > 0.999`, and not with `===`.

### The Names of the Game

Phi writes `phi-names.d.ts` in the project folder. It lists actions, axes, collision layers, render textures and view layers from `phi.toml`. It also lists engine actions, prefab and asset paths, model clip names, the bone names of animated models, the markers and the cloth names of the model placements, the emitter names of effects and the kind of each material (`mesh`, `screen` or `sky`). A material file that is not valid stops the names with the file and the JSON path of the error. Engine actions include `pause` and the `ui_` actions. Scene names come from the scene files in the folder of the entry scene. It adds these names to the `GameNames` interface of `phi-engine/game` by module augmentation. Include this file in the game's `tsconfig.json` and commit it to the game repository.

* `phi new` writes the file of the new project.
* `phi run` writes the file at the start. It uses desktop file events to update the names after a change to `phi.toml`, the scene folder, `prefabs/` or `assets/`. The running game uses its input map and scenes from startup. A desktop asset save reloads the file at its existing handle. A failed reload keeps the old data. An Animator can still play an available clip while its file reloads. If the file has no ready value, the call reports a load in progress or the load error. This also works in JavaScript games. If `phi.toml` does not parse, Phi logs one warning for the error and keeps the last names file.
* `phi types` writes the file now, for example before a commit with no game run.
* `phi build --web` checks the file and leaves it as it was. A missing or stale file gives the error of `phi types --check`.

```ts
// phi-names.d.ts, made by phi
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "jump"
      | "pause"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_x";
    scenes:
      | "scenes/main.scn"
      | "scenes/title.scn";
    layers:
      | "props"
      | "world";
    renderTextures:
      | "portal-view";
    viewLayers:
      | "default"
      | "portal";
    prefabs:
      | "prefabs/room.pfb";
    models:
      | "assets/models/hero.glb";
    images:
      | "assets/images/hero.png";
    sounds:
      | "assets/sounds/step.wav";
    effects:
      | "assets/effects/wraith-ink.vfx";
    clips: {
      "assets/models/hero.glb": "Idle" | "Walk";
    };
    bones: {
      "assets/models/hero.glb": "Armature" | "Hips" | "Spine" | "Head";
    };
    markers: {
      "assets/models/hero.glb": {
        "step": "Walk";
      };
    };
    cloth: {
      "assets/models/hero.glb": "scarf";
    };
    emitters: {
      "assets/effects/wraith-ink.vfx": "plume" | "trail";
    };
    materials: {
      "assets/materials/storm-sky.mat": "sky";
    };
    cubeMaps:
      | "assets/sky/storm-diffuse.ktx2"
      | "assets/sky/storm-specular.ktx2";
    fonts:
      | "fonts/Bangers-Regular.ttf"
      | "fonts/Exo2-Regular.ttf";
    audioBuses:
      | "effects"
      | "music";
  }
}
```

```bash
phi types            # write the file of the project in this folder, if its names changed
phi types my-game    # write the file of the project in my-game
phi types --check    # write nothing, and exit with 1 if the file is missing or out of date
```

The name lists are in sorted order, one name on each line, so a diff shows each added or removed name. A list with no names is `never`. The clip map has one line per model and uses an empty record if the project has no models. The bone map has one line per model with an Animator and uses an empty record if no model has one. The `clips` map reads names from glTF JSON without loading animation buffers. It uses the same names as playback, including `Animation0` for the first unnamed animation. Clip names are sorted and a model with no clips maps to `never`. The `bones` map has the node names of each model with a skin or a clip, each non-empty name one time, in depth-first order from the default scene. A node with no name is `Node` and its index, as in the model loader. A model file change updates the maps. An invalid model JSON keeps the last valid names file. The `emitters` map has one line per effect, with the emitter names in sorted order, and uses an empty record if the project has no effects. Phi parses each effect as the effect loader does, but does not load its images, so a saved `.vfx` with a new emitter updates the map. An effect file that does not parse keeps the last valid names file, and the error gives the file and the JSON path. The `cubeMaps` list has each `.ktx2` file of the assets folder. A new or removed cube file updates the list while the game runs. The `markers` map has one entry per placed model with markers. Each marker name maps to the clips that have it, from the `markers` and `clip_files` of the `animator` field of all scene and prefab placements of the model. It uses an empty record if no placement has markers. The `cloth` map has one entry per placed model with a `physics_rig` that has a `cloth` list. It has the piece names of all scene and prefab placements of the model, so a model in two prefabs has the names of both. It uses an empty record if no rig has cloth. A scene or prefab file that does not parse stops `phi types` with the file and the JSON path, and the names watch logs one warning and keeps the last names file. When two placements give one marker of a clip other times, `phi types` writes the file and gives a warning, such as `assets/models/characters/harrow.glb: Right_Hook contact is 0.4 in prefabs/harrow.pfb and 0.41 in scenes/arena.scn.` The `fonts` list has each path of `[ui] fonts` in `phi.toml`, in sorted order, also before the file is there. A change to `phi.toml` updates the list while the game runs. The `audioBuses` list has each bus of `[audio.buses]` in `phi.toml`, in sorted order, and a change to `phi.toml` also updates it. Prettier does not check the file. A project whose scripts entry is a JavaScript file gets no file, because it has no type check.

The SDK calls take these names as types, so TypeScript finds a wrong name before the game runs:

| Type | Module | Names | Calls |
| :--- | :--- | :--- | :--- |
| `ActionName` | `phi-engine/input` | `actions` | `Input.action(name, question)` |
| `AxisName` | `phi-engine/input` | `axes` | `Input.axis()`, `Input.vector()` |
| `ScenePath` | `phi-engine/scene` | `scenes` | `Scene.change()` |
| `LayerName` | `phi-engine/physics` | `layers` | The collider layers and masks in `this.scene.spawn()` |
| `ClothName<M>` | `phi-engine/physics` | `cloth` | `rig.cloth(name)` of a `PhysicsRig` of model `M` |

```ts
import { Input, Press } from "phi-engine/input";
import { Component, Scene, type ScenePath } from "phi-engine/scene";

const TITLE_SCENE: ScenePath = "scenes/title.scn";

export class Walker extends Component {
  public speed = 4;

  override onUpdate(dt: number): void {
    this.transform2d.x += Input.axis("move_x") * this.speed * dt;
    if (Input.action("pause", Press.WasPressed)) Scene.change(TITLE_SCENE);
    // Input.action("jmup", Press.WasPressed) is a TypeScript error, because "jmup" is not an ActionName.
  }
}
```

The `phi-engine/assets` module has a type for each asset kind. Phi lists files in `assets/` and its subfolders. It does not list hidden files or folders.

| Type | File extensions |
| :--- | :--- |
| `ModelPath` | `.glb`, `.gltf` |
| `ImagePath` | `.png`, `.jpg`, `.jpeg` |
| `SoundPath` | `.wav`, `.ogg` |
| `EffectPath` | `.vfx` |
| `MaterialPath` | `.mat` |
| `CubeMapPath` | `.ktx2` |

`AssetPath` is the union of these types. Other files, such as `.bin` files, are not names. `MeshPath` adds a mesh and primitive number to a `ModelPath`. The material image type `TexturePath` accepts an `ImagePath` or a model image label such as `assets/models/crate.glb#Texture0`. TypeScript checks the model path and the form of the label, not the numbers in the file.

```ts
import type { ImagePath, MeshPath, SoundPath } from "phi-engine/assets";

export const hero: ImagePath = "assets/images/hero.png";
export const step: SoundPath = "assets/sounds/step.wav";
export const heroMesh: MeshPath = "assets/models/hero.glb#Mesh0/Primitive0";
// An ImagePath cannot take the step sound path.
```

The names of render textures and view layers come from `[render_textures]` and `[render]` in `phi.toml`. The layer `default` is always present.

```ts
import type { RenderTextureName, ViewLayerName } from 'phi-engine/render';

const portalTexture: RenderTextureName = 'portal-view';
const portalLayer: ViewLayerName = 'portal';
```

A name that does not occur in the project gives a TypeScript error. During a game phase, a wrong name gives an error with the known names. Before the first phase, TypeScript checks the names and the SDK checks their form. The engine checks the names in commands.

Use `TextureLink` for a sprite or interface image. It accepts an image file or a named render texture. The material form, `MaterialTexture`, also accepts model image labels.

```ts
import type { MaterialTexture } from 'phi-engine/render';

const feed: MaterialTexture = { renderTexture: 'map' };
```

### Texture cameras and view layers

The clear colours and clip plane are read-only snapshots. To change them, assign a complete colour or plane.

Use `get(TextureCamera3D)`, `get(TextureCamera2D)` and `get(ViewLayer)` to read and change the data on an entity. Use `ViewLayer.name` for its layer. An entity without a ViewLayer draws on the default layer. The camera `layers` property takes `'all'` or a list of view layer names. An empty list draws no meshes or sprites.

| Data | Properties |
| :--- | :--- |
| Both texture cameras | `target`, `order`, `active`, `layers` |
| `TextureCamera2D` | `halfHeight`, `clear` |
| `TextureCamera3D` | `fovDegrees`, `near`, `far`, `clear`, `clipPlane` |

The `clear` value of a camera is `'sky'` or a Color. `Camera.main2D.clear` gives the same form for the main 2D camera. A 3D texture camera's clip plane is `null` or a point and normal in world space. Give the complete colour or plane to the setter. A wrong numeric value or zero plane normal gives an error at the call.

A script can create a camera or layer in an entity blueprint. Scene and prefab data use the same names. This component makes a map view.

```ts
import { Component } from 'phi-engine/scene';

export class MakeMap extends Component {
  override onStart(): void {
    this.scene.spawn({
      textureCamera2d: {
        target: 'map',
        halfHeight: 20,
        layers: ['default', 'minimap'],
      },
    });
  }
}
```

The main cameras stay resources. Read their current position, lens and layers with `Camera.main2D` and `Camera.main3D` during a game step. These snapshots are read-only. A call to `Camera.set2D` or `Camera.set3D` changes the snapshot in that phase. Use the optional `layers` field to change the main camera mask.

```ts
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class FollowMap extends Component {
  override onUpdate(): void {
    const { x, y } = this.transform2d;
    Camera.set2D(x, y, { halfHeight: 12, layers: ['default'] });
  }
}
```

Give an options object as the third argument. For example, use `Camera.set3D(position, target, { fovDegrees: 50 })`.
A number or an out-of-range lens value gives an error before the camera changes. Without a layer option, the camera keeps its mask. Main camera half-height has a minimum of 0.5. Its field of view is from 15 to 110 degrees.

A portal view can read the main camera and turn its texture camera to the far portal. `Quaternion.inverse()` gives the inverse of a unit rotation.

```ts
import { Camera, TextureCamera3D } from 'phi-engine/render';
import { Quaternion, Vector3 } from 'phi-engine/math';
import { Component, type Entity } from 'phi-engine/scene';

const HalfTurn = Quaternion.fromAxisAngle(Vector3.Up, Math.PI);

export class PortalView extends Component {
  show(near: Entity, far: Entity): void {
    const lens = this.get(TextureCamera3D);
    if (!lens) return;
    const eye = Camera.main3D;
    const eyeTurn = Quaternion.lookRotation(eye.target.sub(eye.position), eye.up);
    const nearTurn = near.worldTransform3d.rotation;
    const farTurn = far.worldTransform3d.rotation;
    const toFar = farTurn.multiply(HalfTurn).multiply(nearTurn.inverse());
    const offset = eye.position.sub(near.worldTransform3d.position);

    this.transform3d.position = far.worldTransform3d.position.add(toFar.rotate(offset));
    this.transform3d.rotation = toFar.multiply(eyeTurn);
    lens.active = true;
    lens.clipPlane = {
      point: far.worldTransform3d.position,
      normal: farTurn.rotate(new Vector3(0, 0, -1)),
    };
  }
}
```

This camera has a parent at the world origin with an identity rotation and scale. Thus its local transform is also its world transform.

Without `phi-names.d.ts`, each name type is `never`. TypeScript rejects each name. Run `phi types` to write the file. Entity names and tags stay `string`, because the scripts make them while the game runs.

### Collision Layers

Give the project between 1 and 32 unique layer names in `phi.toml`.

```toml
[physics]
layers = ["world", "props"]
```

Run `phi types` to update the layer names in the game types. This component spawns a default 3D box collider on the props layer.

```ts
import { Component } from "phi-engine/scene";

export class PropSpawner extends Component {
  override onStart(): void {
    this.scene.spawn({
      collider3d: { layers: ["props"], mask: ["world"] },
    });
  }
}
```

Both colliders must accept a layer of the other collider. Without a layer list, a collider uses the first layer. Without a mask, it accepts all layers. An empty mask accepts none. A wrong layer name is a TypeScript error and throws during a script spawn.

### Play sound files

Put WAV and Ogg sound files in `assets/`. Run `phi types` to add their paths to the names file. `Audio.play()` plays a sound file by its `SoundPath` on the desktop and in the browser.

The default volume is 1 and the default loop value is false. A negative or non-finite volume gives a `RangeError`, as does a volume outside the float range of the engine. A malformed path or a path not in the sound inventory gives an error at the call. A listed file that cannot be read gives an asset load error. A sound that is not ready starts after it loads, and the game does not wait. Phi logs one warning for each path of a late one-shot. A late loop, such as music, gives no warning.

In a browser, the first key or mouse press in the game starts audio output. Phi drops one-shot requests before that press. It keeps loop requests and starts them when the output and the file are ready.

```ts
import { Audio, type PlayingSound } from "phi-engine/audio";
import { Component } from "phi-engine/scene";

export class LevelMusic extends Component {
  private music: PlayingSound | null = null;

  override onStart(): void {
    this.music = Audio.play("assets/sounds/music.ogg", { volume: 0.4, loop: true });
  }

  override onDestroy(): void {
    this.music?.stop();
  }
}
```

`stop()` does nothing when a sound has ended. Sound playback continues across a scene change unless a script stops it. A script reload stops the sounds of the previous script session.

`Audio.play()` also takes a `bus` (see "Audio buses in phi.toml" below) and `fadeInSeconds`. A sound with no bus goes to the master volume only. A fade-in starts from silence. `PlayingSound` gives:

| Member | Use |
| --- | --- |
| `volume` | The linear volume of the sound. A new value takes effect at once. |
| `playing` | Read-only. True while the sound waits for its file, plays, or fades out after `stop()`. |
| `bus` | Read-only. The bus of the sound, or `null`. |
| `fadeTo(volume, { seconds })` | Fades the volume from its current value. |
| `stop({ fadeSeconds })` | Stops the sound, after a fade out when `fadeSeconds` is more than 0. |

### Audio buses in phi.toml

A project names its audio buses in the `[audio.buses]` table of `phi.toml`. Each bus has a start `volume`, a linear volume where 1 is the level of the file. The default is 1. The [saved settings of the player](#save-the-settings-of-the-player) replace the start volumes and the master volume.

```toml
[audio.buses]
music = { volume = 0.8 }
effects = {}
```

- A bus name has 1 to 32 letters, digits, `_` or `-`, and starts with a letter, such as `music`.
- A project has 32 buses or fewer. A project with no `[audio]` table has no buses.
- A volume is finite and 0 or more. A bus takes only `volume`.
- `phi types` writes the bus names to the `audioBuses` list of `phi-names.d.ts`. `AudioBusName` from `phi-engine/audio` is one of these names, so a misspelt bus name is a TypeScript error. With no names file, no bus name is valid.
- Phi reads `phi.toml` at start, so restart the game after you add a bus.

A bad table stops the project at start. The error gives the `[audio.buses]` line of `phi.toml` and the cause:

```text
phi.toml line 7: audio: [audio.buses]: "Music Bus" needs 1 to 32 letters, digits, _ or -, starting with a letter, such as music.
```

The other causes are below. An unknown name and a bus that is not a table give the line of the bus.

```text
phi.toml line 7: audio: [audio.buses] has 40 buses. Phi allows 32.
phi.toml line 7: audio: [audio.buses] music: volume needs a finite value of 0 or more, such as 0.8. It got -1.
phi.toml line 8: audio.buses.music: unknown name "muted". It has volume.
phi.toml line 8: audio.buses.music: invalid type: floating point `0.8`, expected a bus table such as { volume = 0.8 }
```

### Buses, the master volume and fades in scripts

`Audio.bus(name)` gives the `AudioBus` of a bus of `[audio.buses]`. Each call with the same name gives the same object. `Audio.volume` is the master volume of all output, and its start value is 1. The output volume of a sound is the product of its volume, the volume of its bus and the master volume. A bus at 0.5 and a loop at 0.8 on it give 0.4.

| `AudioBus` member | Use |
| --- | --- |
| `name` | Read-only. The bus name. |
| `volume` | The linear volume of the bus. A new value takes effect at once. |
| `muted` | A mute keeps the volume, so an unmute goes back to the same level. |
| `fadeTo(volume, { seconds })` | Fades the volume of the bus from its current value. |
| `stopAll({ fadeSeconds })` | Stops each sound on this bus, also the sounds of agents. |

The volume of a bus belongs to the player. A game reads and sets bus volumes for the settings of the player, such as a volume slider, and does not change them for its own effects. `Settings.save()` also saves them, so an effect on a bus with a slider would change the choice of the player. For an effect, such as quiet music in a pause menu, change the volume of the sound. Then a player who set the music bus to 0.2 still hears it at 0.2 after the menu.

```ts
import { Audio, type AudioBusName } from "phi-engine/audio";
import { Slider } from "phi-engine/ui";

export function busSlider(label: string, name: AudioBusName): Slider {
  const bus = Audio.bus(name);
  return new Slider(label, (value) => { bus.volume = value / 100; }, {
    min: 0, max: 100, step: 10, value: Math.round(Math.min(bus.volume, 1) * 100),
  });
}
```

A module can keep one music track over many scenes, because sounds continue across a scene change. A return to a scene with the same track starts no second loop:

```ts
// music.ts
import type { SoundPath } from "phi-engine/assets";
import { Audio, type PlayingSound } from "phi-engine/audio";

let current: { path: SoundPath; sound: PlayingSound } | null = null;

/** Plays one music loop. The same track plays on, and a new track crossfades in. */
export function playMusic(path: SoundPath, seconds = 2): void {
  if (current?.path === path && current.sound.playing) return;
  current?.sound.stop({ fadeSeconds: seconds });
  current = { path, sound: Audio.play(path, { bus: "music", loop: true, fadeInSeconds: seconds }) };
}

/** Fades the music track. The volume of the music bus stays the choice of the player. */
export function fadeMusic(volume: number, seconds = 0.4): void {
  current?.sound.fadeTo(volume, { seconds });
}
```

The pause menu lowers the music track through this module, and gives it its full volume again when it closes:

```ts
import { Game } from "phi-engine/game";
import { fadeMusic } from "./music";

export function openPauseMenu(): void {
  Game.pause();
  fadeMusic(0.3);
}

export function closePauseMenu(): void {
  fadeMusic(1);
  Game.resume();
}
```

- A fade uses an equal power curve on the frame clock. A fade of 0 seconds is a set. A set or a new fade ends the fade before it, and a new fade starts from the current value.
- Audio needs the step data. Before the first step, such as in code at the top of a module, `Audio.bus()`, `Audio.play()` and a get or a set of `Audio.volume` give the error `Use Audio during a game step, such as in onStart().` So a set at the top of a module does not get lost with no error.
- The getters give the state from the start of the script phase. A set or a `fadeTo()` with 0 seconds changes the getter at once. During a fade, the getter gives the value of the last step.
- `playing` becomes false in the step after a sound ends. A `stop()` or a `stopAll()` of its bus with no fade makes it false at once. Stops from agents or tools reach the getters through the step data.
- A volume change or a `fadeTo()` of a sound during its stop fade does nothing, because the stop fade has priority. A second stop with a fade also does nothing. A stop with no fade ends the sound at once, also during a stop fade.
- Volumes and times are linear values and seconds, finite, 0 or more, and in the 32-bit float range. Other values give a `RangeError` at the call, for example `AudioBus.volume needs a volume of 0 or more, such as 0.5. It got -0.5.` or `PlayingSound.stop needs a fade time of 0 seconds or more, such as 1. It got Infinity.`
- In a JavaScript game, options that are not an object, or a mute that is not true or false, give a `TypeError` at the call, for example `AudioBus.fadeTo needs the time in { seconds }, such as { seconds: 0.5 }. It got 0.4.`
- A bus name that is not in `[audio.buses]` is a TypeScript error. In a JavaScript game it gives an `Error` at the call, for example `Audio.bus needs a bus of [audio.buses] in phi.toml, such as music. It got musik. The buses are effects, music.`
- Rust checks each command again, because the wire is a public format. A bad command does not stop the other commands of the step.

## Save the settings of the player

`Settings` from `phi-engine/settings` keeps the choices of the player for the next start of the game. They are for all scenes and all save slots:

```ts
import { Component } from "phi-engine/scene";
import { Settings } from "phi-engine/settings";
import { Button, Choice, Column, Layer } from "phi-engine/ui";

const TEXT_SCALES = [1, 1.5, 2];

export class TextSizeMenu extends Component {
  static runsWhenPaused = true;

  override onStart(): void {
    const size = new Choice(
      "Text size",
      ["100%", "150%", "200%"],
      (selected) => {
        Settings.textScale = TEXT_SCALES[selected] ?? 1;
        Settings.save();
      },
      { selected: Math.max(0, TEXT_SCALES.indexOf(Settings.textScale)) },
    );
    const reset = new Button("Reset", () => {
      Settings.reset();
      Settings.save();
      size.selected = 0;
    });
    this.ui.add(new Layer({ anchor: "center" }, [new Column({}, [size, reset])]));
  }
}
```

| `Settings` member | Use |
| :--- | :--- |
| `textScale` | The text size that the player selects, from 1 to 2. See [Text Size](#text-size). |
| `vibration` | The strength of all gamepad vibration that the player selects, from 0 (off) to 1. It multiplies each pulse of `Input.vibrate`, also the pulses that play now. At 0, `Input.vibration` is `off`. See [Gamepad vibration](#gamepad-vibration). |
| `save()` | Saves all settings of the player, which are the text size, the vibration strength, the volumes and the mutes of `Audio`, the display, the graphics and the render level. During a fade of a bus, it saves the volume at the end of the fade. A change with no save is only for this run. |
| `reset()` | Gives each setting the value that the game has with no saved settings. These are the values of `phi.toml`, the text size 1, the vibration strength 1, a master volume of 1 and no mute. A `reset()` alone does not change the settings file, so call `save()` after it. |
| `saveState` | Tells what happened to the last save in this run. |

| `saveState.state` | The last save |
| :--- | :--- |
| `none` | The game saved no settings in this run. |
| `saving` | The game saved, and the write did not end yet. |
| `saved` | The settings are in the settings file, or in the storage of the page. |
| `failed` | Phi could not write the settings. `saveState.reason` tells why, for the log or a notice. The settings stay in this run. |

- **Window changes**: a `reset()` that changes the window mode, the window size or the monitor waits for a confirm, as in [Confirm or revert](RENDERING.md#confirm-or-revert). With no confirm, the old window comes back after 15 seconds. A `save()` before the confirm writes the old window values, so save after it. A script confirms with `Display.confirm()` (see [Change the display](#change-the-display)).
- **Values after a `reset()`**: only `textScale` and `vibration` have their start values at once. The volumes and mutes of `Audio`, and the values of `Display`, are new in the next step. So a menu that also shows volumes sets its sliders again in that step.
- **Render level**: a level of `--render-level` stays in this run, also after a `reset()`. The file gets the level of the player.
- `save()`, `reset()` and a set of `textScale` or `vibration` work only in a game step, which is a hook or a callback that Phi calls. At a different time, such as at the top of a module or after an `await`, they give an error, such as `Use Settings.save() during a game step, such as in onStart().`
- If a step fails, Phi keeps the changes of the text size, of the vibration strength and of the volumes of `Audio`, the resets and the saves that the scripts made in it before the error.
- **In a browser**: a page saves the text size, the vibration strength, the volumes, the graphics and the window mode in its storage, and uses them again after a reload. It does not save the other display values and the render level. With a full or a blocked storage, the state is `failed` with the reason. If two tabs of one game save, the last save wins.
- A run with no window keeps the settings only in memory, unless `--saves` gives a folder.

[RENDERING.md](RENDERING.md#the-settings-file) describes the file.

## Change the display

`Display` from `phi-engine/settings` changes the window and the frame rate, for example in a settings menu. A bad video mode can give a black screen. Thus a change of the window waits, and the old window comes back if the player does not keep the new one:

```ts
import { Component } from "phi-engine/scene";
import { Display, Settings, type DisplayMode } from "phi-engine/settings";
import { Button, Choice, Column, Layer, Text } from "phi-engine/ui";

const label = (m: DisplayMode) => `${m.width} x ${m.height} at ${m.refreshRate} Hz`;

export class DisplayMenu extends Component {
  static runsWhenPaused = true;

  private window!: Choice;

  private menu!: Layer;

  private prompt!: Layer;

  private countdown!: Text;

  override onStart(): void {
    const { supports, modes, current } = Display;
    this.window = new Choice("Window", supports.windowModes, (i) =>
      Display.apply({ windowMode: supports.windowModes[i] }),
    );
    const column = new Column({ gap: 12 }, [this.window]);
    if (supports.modes) {
      const labels = modes.map(label);
      const now = current.mode ? labels.indexOf(label(current.mode)) : 0;
      // The choice only selects, so a player can go past a mode that the system refuses.
      const resolution = new Choice("Fullscreen resolution", labels, () => {}, {
        selected: Math.max(0, now),
      });
      column.add(resolution);
      column.add(
        new Button("Use this resolution", () =>
          Display.apply({ mode: modes[resolution.selected] }),
        ),
      );
    }
    this.menu = this.ui.add(new Layer({ anchor: "center" }, [column]));

    this.countdown = new Text("");
    this.prompt = this.ui.add(
      new Layer({ anchor: "center", modal: true, visible: false }, [
        this.countdown,
        new Button("Keep", () => {
          Display.confirm();
          Settings.save();
        }),
        new Button("Revert", () => Display.revert()),
      ]),
    );
  }

  override onUpdate(): void {
    const { change, current, supports } = Display;
    // The window can also change after a revert, or from the system.
    this.window.selected = Math.max(0, supports.windowModes.indexOf(current.windowMode));
    this.menu.visible = change.state !== "waiting";
    this.prompt.visible = change.state === "waiting";
    if (change.state === "waiting") {
      this.countdown.text = `Keep these settings? Revert in ${Math.ceil(change.secondsLeft)} s`;
    }
  }
}
```

| `Display` member | Use |
| :--- | :--- |
| `supports` | What `apply()` can change here: `windowModes` (a list), `modes`, `sizes`, `monitors`, `vsync` and `frameLimit`. A menu shows only these options. |
| `monitors` | The monitors, each with `id`, `width`, `height` and `primary`. The `id` is not a name for the player. Show the position in the list and the size, such as `Monitor 1 (2560 x 1440)`. |
| `windowMonitor` | The `id` of the item of `monitors` that has the window, also when the player selected no monitor. It is `null` when the display gives no list of monitors, as in a browser or on Wayland, or when the system gives no monitor of the list for the window. After `apply({ monitor })`, `current.monitor` has the new monitor at once, and `windowMonitor` has the old one until the window moved. When the window moves, the next step has the new value. The game does not save it. |
| `modes` | The video modes for exclusive fullscreen, largest first. When the window moves to another monitor, `windowMonitor` and `modes` change in the same step. |
| `current` | The values that the display uses now, also while a change waits. `mode`, `size` and `monitor` are `null` if nobody selected one. When the player moves or resizes the window, `monitor` and `size` follow it. When the monitor goes away, `monitor` is `null` until the player selects it again. |
| `apply(patch, options)` | Changes the values of the patch. The other values stay. |
| `confirm()` | Keeps the change that waits. Call `Settings.save()` after it to save the change. |
| `revert()` | Puts the old values back, if a change waits. |
| `change` | The state of the last change of the window. |

| Value of the patch | What it does | Waits for `confirm()` |
| :--- | :--- | :---: |
| `windowMode` | `"windowed"`, `"borderless"` (covers the display at its video mode) or `"fullscreen"` (exclusive fullscreen, or the full monitor in a browser) | Yes |
| `mode` | Goes to exclusive fullscreen at this item of `Display.modes` | Yes |
| `size` | Goes to a window of this size in physical pixels, from 1 to 16384 for each side | Yes |
| `monitor` | Moves the window to the monitor with this `id` | Yes |
| `vsync` | Waits for each refresh of the display, or not | No |
| `frameLimit` | The largest number of frames in each second, 20 or more. `0` is no limit | No |

| `change.state` | The last change of the window |
| :--- | :--- |
| `none` | The window did not change in this run, or the last call asked for the values that it had. |
| `waiting` | The change waits for `confirm()`. `change.secondsLeft` has the time that is left. |
| `kept` | The player kept the change. |
| `reverted` | The old window is back. `change.reason` is `player` after `revert()`, `timeout` at the end of the time, `refused` if the system or the browser refused the mode, or `window-lost` if the window closed. |

- **The time** is 15 seconds. `Display.apply(patch, { confirmSeconds: 20 })` sets a time from 5 to 60 seconds. It is real time, so it also runs while the game is paused. A second change starts the time again, but the old window stays the one from before the first change.
- **A wrong change** gives an error at the call and changes nothing, such as `Display.apply cannot use the window mode 'fullscreen' here. Display.supports.windowModes has windowed, borderless.` A patch cannot have a `mode` and a `size`, because one is for fullscreen and the other is for a window.
- **What works now**: a desktop window can change each value, but no monitor on Wayland. `modes` is empty where the system has no exclusive fullscreen, such as Wayland ([the limits of each system](RENDERING.md#the-limits-of-each-system)). In a browser, the game starts as `windowed`, and `apply()` can change only the window mode. There, `current.vsync` and `current.frameLimit` have the values of `phi.toml`, which the browser ignores. A game with no window, such as a test, has two monitors and three modes.
- **Fullscreen in a browser**: the browser permits fullscreen only after a click or a key press of the player. So call `apply({ windowMode: 'fullscreen' })` in the function of a button, and it starts at once. Else it starts at the next click or key press, and `current.windowMode` is `windowed` until then. The press of a gamepad does not count for the browser. The time starts again when fullscreen starts. Escape leaves fullscreen, and during the wait the `change.reason` is `player`. A saved `fullscreen` starts at the first click or key press after a load. `windowModes` has only `windowed` if the page does not permit fullscreen, for example in a frame from a different origin with no `allow="fullscreen"`.
- **The next start** has the window mode, the mode, the size and the monitor of the last `Settings.save()`, with no wait. [RENDERING.md](RENDERING.md#what-the-next-start-has) tells what happens when a saved value is not there.
- `apply()`, `confirm()` and `revert()` work only in a game step, as `Settings.save()` does. A read of `Display` before the first step, such as at the top of a module, gives an error.
- `Display` has the result of a call at once. The window changes at the end of the step. After a `Settings.reset()`, `Display` has the new values in the next step.
- If a step fails, Phi keeps the display changes that the scripts made in it before the error, so that the window and a save in the same step have the same values.

A pixel art game wants a window that is a multiple of its picture. Where `sizes` is false, the window does not change:

```ts
const PICTURE = { width: 320, height: 180 };

function setWindowScale(scale: number): void {
  if (!Display.supports.sizes) return;
  Display.apply({ size: { width: PICTURE.width * scale, height: PICTURE.height * scale } });
}
```

[RENDERING.md](RENDERING.md#confirm-or-revert) gives the rules of the wait.

## Save the data of the player

`SaveFile` from `phi-engine/save` keeps data between two starts of a game, such as the progress of a level game or the best score. Define each save one time, in a module of its own:

```ts
// scripts/save/progressFile.ts
import { SaveFile } from "phi-engine/save";

export interface Progress {
  highestLevel: number;
  bestSeconds: number[];
}

export const ProgressFile = SaveFile.define<Progress>("progress", {
  version: 1,
  defaults: { highestLevel: 1, bestSeconds: [] },
});
```

Then load and save the data in a component:

```ts
import { Component, type Entity } from "phi-engine/scene";
import { ProgressFile } from "@/save/progressFile";

export class LevelGoal extends Component {
  level = 1;

  override onTriggerEnter(other: Entity): void {
    if (other.name !== "Player") return;
    const progress = ProgressFile.load();
    progress.highestLevel = Math.max(progress.highestLevel, this.level + 1);
    ProgressFile.save(progress);
  }
}
```

A small game can let TypeScript find the type of the data from the defaults:

```ts
const ScoreFile = SaveFile.define("score", { version: 1, defaults: { best: 0 } });

/** Saves only a new record, so a lower score does not replace it. */
export function reportScore(score: number): void {
  if (score > ScoreFile.load().best) ScoreFile.save({ best: score });
}
```

| `SaveFile` member | Use |
| :--- | :--- |
| `load()` | Gives a new copy of the data, or of the defaults when the slot has no data. A change of the copy does not change the save. |
| `save(value)` | Replaces the data of the slot. `load()` gives the new data at once, also in the same step. The game does not wait for the disk. |
| `delete()` | Removes the data of the slot. |
| `state` | Tells what happened to the data. See the table below. |
| `slot(name)` | A different slot of the same save, such as the profile of a second player. The first slot is `main`. |
| `slots` | The names of the slots that have data, in alphabetical order. |
| `name`, `slotName` | The name of the save and of the slot. |

Slots keep the data of more than one player:

```ts
const pip = ProgressFile.slot("pip");
if (pip.state.state === "recovered") this.showNotice("Your save was damaged. A new one starts.");
pip.save({ ...pip.load(), highestLevel: 2 });
const names = ProgressFile.slots; // ["main", "pip"]
```

| `state.state` | The data of the slot |
| :--- | :--- |
| `new` | The slot has no data, so `load()` gives the defaults. |
| `loaded` | The data comes from an earlier start of the game. |
| `upgraded` | The data comes from an older version of the game and went through the upgrade steps. |
| `saving` | The game saved, and the write did not end yet. |
| `saved` | The last save is on the disk, or in the storage of the page. |
| `recovered` | The file is damaged or an upgrade step failed, and there is no good backup. So `load()` gives the defaults. The next save keeps the old file with a `.bad` name. |
| `newer` | A newer version of the game or of Phi made the save. `load()` gives the defaults, and a save changes nothing. `delete()` makes the slot free. The log has one line about it. |
| `failed` | Phi could not read or write the save. `state.reason` tells why, for the log or a notice. |

After a failed write, the new data stays in memory until the game closes, so the player can play on and the game can save again. If Phi could not read a save, then `load()` gives the defaults, and a save changes nothing. In both cases the log has the reason. A page with a blocked storage is different. It has no old data to protect, so a save stays in memory until the page closes. There, `delete()` changes nothing, and the log has the reason.

### Change the form of the data

A new version of a game can need its data in a new form. Add 1 to `version`, and add one upgrade step for the new version. The step gets the data of the version before it, and gives the data of its own version:

```ts
import { SaveFile } from "phi-engine/save";

export interface Progress {
  highestLevel: number;
  bestSeconds: number[];
  hints: boolean;
}

export const ProgressFile = SaveFile.define<Progress>("progress", {
  version: 3,
  defaults: { highestLevel: 1, bestSeconds: [], hints: true },
  upgrades: {
    // Version 1 had the name `level`.
    2: ({ level, ...old }) => ({ ...old, highestLevel: level }),
    // Version 2 had only the best time of all levels.
    3: ({ best, ...old }) => ({ ...old, bestSeconds: typeof best === "number" ? [best] : [] }),
  },
});
```

A save of version 1 goes through step 2 and then through step 3. A save of version 2 goes only through step 3. After the steps, a top-level field that is missing or `undefined` gets its default value. So `hints` needs no step, and step 2 can also get a save with no `level`. A game that only adds a field with a default can keep its version.

- Keep each old step, because a player can start the new game with a very old save. `SaveFile.define()` gives an error for a missing step, such as `` SaveFile 'progress' has no upgrade step 2. Add `2: (old) => ({ ...old })`. ``
- The fields of `old` have the type `unknown`, because TypeScript cannot know the data of an older game. Check a field before you use it, as step 3 does.
- The last step can have the type of the data as its return type. TypeScript then finds an error in the name of a field. Such a step gives each field, so it checks each old field and does not use `...old`:

  ```ts
  import type { SavedFields } from "phi-engine/save";

  const toVersion3 = ({ highestLevel, best }: SavedFields): Progress => ({
    highestLevel: typeof highestLevel === "number" ? highestLevel : 1,
    bestSeconds: typeof best === "number" ? [best] : [],
    hints: true,
  });
  ```

- The steps run at the first `load()`, `save()` or `state` of the slot. The state is then `upgraded`. The file on the disk changes only with the next save.
- A step can run again, for example after a script error. So a step uses only `old`, and has no other effect. A step cannot use a `SaveFile`.

If a step throws an error, or gives a value that JSON cannot keep, the game does not stop. Phi uses the backup of the save, which is the save before the last one. The backup also goes through its steps. If there is no good backup, `load()` gives the defaults and the state is `recovered`. The log has the name of the save and the reason.

A save that a step refused is not lost. Its file stays as it is until the next save of the slot, so a corrected game loads it at its next start. A reload of the scripts is not a new start, so stop the game and start it again after you correct a step. The next save keeps a copy of each refused save, also of the backup, with a name with `.bad`, such as `main.bad.json`. A page keeps no backup, so there the state is `recovered` at once.

### Rules for the data

- The data is a plain object that JSON can keep, with numbers, texts, booleans, `null`, arrays and plain objects. A value such as `NaN`, `undefined`, a function, a `Date`, a `Map` or a `Vector2` is an error at the call of `save()`, for example `SaveFile 'progress' slot 'main' cannot save level. NaN is not JSON.`
- Half of an emoji in a text is also an error, because JSON cannot keep it. Cut a name with `Array.from(name).slice(0, 8).join("")`, not with `name.slice(0, 8)`. In other texts that a script sends, such as a log line, an interface text or the name of an entity, half of an emoji shows the replacement character U+FFFD, and the step continues. Only a save refuses it, so that the data of a player does not change with no message.
- The data of one slot has at most 100 levels and 1 MiB (1048576 bytes) of JSON.
- The names of a save and of a slot have 1 to 64 letters, digits, `-` and `_`. Two names cannot differ only in upper and lower case, because Windows and macOS would use one file for them.
- `version` is the version of the form of the data, from 1. Data of a higher version gives the state `newer`. Data of a lower version goes through the upgrade steps (see [Change the form of the data](#change-the-form-of-the-data)).
- A top-level field that the data does not have gets its value from `defaults`, for each version of the data. Phi does not look inside the fields, and does not check their types.
- `load()`, `save()`, `delete()`, `state` and `slots` work only in a game step, which is a hook or a callback that Phi calls. At the top of a module, after an `await`, in a timer and in an event of the page such as `pagehide`, they give the error `Use SaveFile during a game step, such as in onStart().` `SaveFile.define()` and `slot()` work at each time.
- Save when the data changes. `Game.quit()` and the close button do not call `onDestroy()`, so do not save there.
- If a step fails, Phi keeps the saves and the deletes that the scripts made in it before the error. This is also true for the script error that stops a game in a page.

### Where the data is

| Run | Data |
| :--- | :--- |
| `phi run` with a window, also with `--rpc` | The folder of the user, as `phi/games/<name of the game>/saves/<save>/<slot>.json`. This folder is in `~/.local/share` or `$XDG_DATA_HOME` on Linux, `%APPDATA%` on Windows and `~/Library/Application Support` on macOS. |
| A web build | `localStorage` of the page. |
| `phi run --screenshot`, `phi run --mcp` and tests | Memory. The run reads and changes no file of the player. |
| Each `phi run` with `--saves <dir>` | The folder `<dir>`, as `<dir>/saves/<save>/<slot>.json`. The run uses `<dir>/settings.toml` for the settings, and no file of the player. |

A save stays after a script reload, a scene change and a close of the game, also when the game saves and calls `Game.quit()` in the same frame. [ARCHITECTURE.md](ARCHITECTURE.md#files-of-the-player-phi_storage) describes the form of the files and the safe write.

An agent can read and change the saves of a running game, for example to test an upgrade step. See [Test a save](MCP_SPEC.md#test-a-save).

## Interface Elements

`phi-engine/ui` makes HUDs and menus from elements. A `Layer` is the root of a tree. `Row` and `Column` hold other elements. The controls `Button`, `Toggle`, `Slider` and `Choice` hold their label. `Text`, `Bar`, `Icon`, `Image` and `Spacer` are the leaves.

```ts
import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { Bar, Column, Layer, Text, Theme } from "phi-engine/ui";

export class StatusDisplay extends Component {
  public lanternLevel = 1;
  private oil!: Bar;
  private night!: Text;

  override onStart(): void {
    const panel = new Column({ gap: 8, padding: 16, background: Theme.panel });
    this.night = panel.add(new Text("Night 1 of 3", { size: "heading" }));
    this.oil = panel.add(new Bar({ value: 1, width: 320, fill: new Color(0.85, 0.54, 0.31) }));
    this.ui.add(new Layer({ anchor: "top-left" }, [panel]));
  }

  override onUpdate(_dt: number): void {
    this.oil.value = this.lanternLevel; // Phi sends the value only when it changes.
  }
}
```

- `this.ui` belongs to the component. The component owns the layers that it adds with `this.ui.add()`. Phi removes them when the component is destroyed, after `onDestroy()`. A component cannot add an element that is in the tree of another component.
- `add()` returns the element that it adds, with its type. `remove()` removes an element and its children.
- Phi sends an element to Rust only after it is in a layer that `this.ui` holds. After that, Phi sends a property only when its value changes. All the changes to one element in one step go in one command. A value that changes and then changes back in the same step sends nothing.
- Lengths are in UI units. A UI unit is one pixel on a 1920 by 1080 window. `this.ui.viewport` gives the window size in UI units, the scale and the text scale of the player.
- A number property must be finite. A setter gives an error for `NaN` or `Infinity`, so the error points to the script line.
- Colours are sRGB, as in CSS. A colour property gives a copy, so set a new `Color` to change it.
- `Theme` gives the default colours and sizes of new elements. Change it at the start of the game.
- When the scripts reload, Rust removes all the elements that the scripts made.
- The window title is the project name, and it does not change during a game. Show messages with `Text` elements.
- The examples show their HUDs with these elements. See `StatusDisplay.ts` in Lampwarden, `PlayerHud.ts` in Neon Survivors and `CraftHud.ts` in Crystal Runner. Lampwarden also names the controls of `Input.lastDevice` in `ControlHelp.ts`, and shows a prompt with a bar that fills while the player holds the light button in `LightPrompt.ts`.

### Images

An `Image` shows an image file or a render texture. Its source is a `TextureLink` from `phi-engine/render`. Use an image path or an object with a `renderTexture` name.

```ts
import { Component } from "phi-engine/scene";
import { Image, Layer } from "phi-engine/ui";

export class MapDisplay extends Component {
  override onStart(): void {
    const map = new Image({ renderTexture: "minimap" }, { width: 224, height: 224 });
    this.ui.add(new Layer({ anchor: "top-right" }, [map]));
  }
}
```

Declare `minimap` in `phi.toml` and set a texture camera to draw it. The Neon Survivors example uses this setup. To show a file, give an image path such as `"assets/images/hero.png"` instead. The image draws when the file is ready. Use `Assets.preload()` before a scene that must show the file at once.

The width and height must be finite and above 0. The tint is a `Color` and defaults to white. Set `source`, `width`, `height` or `tint` to change the image. An unknown render texture name gives an error with the known names. On Basic, a render texture image draws only its tint.

### Buttons and Focus

`new Button(label, onPress, { disabled })` makes a button. The player presses the button that has the focus with the `ui_accept` action, or clicks it. A click presses a button only when the press and the release of the left mouse button are both on that button. Phi calls `onPress` in the next update step, before `onUpdate()`, and only on the button that the player pressed. A disabled button cannot take the focus and cannot be pressed. `label`, `disabled`, `background` and `onPress` can change at any time.

`phi_ui` adds these actions to the input map when the game does not bind them in `phi.toml`:

| Action | Keyboard | Gamepad |
| :--- | :--- | :--- |
| `ui_up`, `ui_down`, `ui_left`, `ui_right` | Arrow keys | D-pad and left stick |
| `ui_accept` | Enter, Space | South (A) |
| `ui_back` | Escape | East (B) |
| `pause` | Escape | Start |

- The direction actions move the focus to the nearest control in that direction. The distance is the gap between the edges of the two controls, so a wide or tall control is as near as a narrow control at the same gap. A control that overlaps the focused control across the direction is nearer than one at the side. At the last control, the focus stays. The first press of a direction gives the focus to the first control. On a focused slider or choice, left and right change the value and do not move the focus.
- A held key or a held stick moves the focus again after 0.4 s, and then each 0.12 s.
- For a tap inside one frame, `onUpdate()` sees `Press.WasPressed` in that frame and `Press.WasReleased` in the next frame. `onFixedUpdate()` sees them in two fixed steps. See [Input in Each Phase](#input-in-each-phase). A quick tap can move the focus or press a button. In a browser, a gamepad tap must last until the next frame. The browser reads the gamepads once in each frame.
- Tab and Shift+Tab are never UI keys. In a browser they move the focus out of the canvas, so the canvas is not a keyboard trap. The desktop uses the same keys.
- When the mouse moves over a control, that control gets the focus. A mouse that does not move does not change the focus. A new window size under a still mouse is not a move, so a modal layer that shows at that time gives the focus to its first control. On Linux with X11, a new place of the window under a still mouse is not a move either. Windows and Wayland can give a new place of the window as a move, and then the control under the mouse gets the focus. Phi has not checked a new size of the canvas under a still mouse in a browser.
- While a modal layer is visible, only the controls of the top modal layer can take the focus, and the first one gets it. The scripts do not see the game actions and axes. An action that the player holds while the modal layer is visible stays hidden until the player releases it, so the press that selects Resume does not also act in the game. The UI actions and `pause` stay visible.
- The focused control has a ring with a width of 3 units and a gap of 3 units, in `#F2C46B`. The shape shows the focus, so the player does not need to see its colour.
- An action can use a direction of a stick in `phi.toml`, as in `{ device = "gamepad_stick", code = "LeftStickUp" }`.
- `Input.lastDevice` is `keyboard`, `mouse` or `gamepad`. It is the device of the last press or move of the player. It is `keyboard` before any input. Use it to show the control help of that device.

### Toggles, Sliders and Choices

```ts
import { Component } from "phi-engine/scene";
import { Settings } from "phi-engine/settings";
import { Button, Choice, Column, Layer, Slider, Toggle } from "phi-engine/ui";

const TEXT_SCALES = [1, 1.5, 2];

export class SettingsMenu extends Component {
  static runsWhenPaused = true;

  override onStart(): void {
    this.ui.add(
      new Layer({ anchor: "center", modal: true }, [
        new Column({ gap: 12, padding: 32, align: "stretch" }, [
          new Toggle("Subtitles", (on) => this.showSubtitles(on), { value: true }),
          new Slider("Music volume", (volume) => this.setVolume(volume), {
            min: 0,
            max: 100,
            step: 10,
            value: 80,
          }),
          new Choice("Text size", ["100%", "150%", "200%"], (selected) => {
            Settings.textScale = TEXT_SCALES[selected] ?? 1;
          }),
          new Button("Back", () => this.close()),
        ]),
      ]),
    );
  }
}
```

- `new Toggle(label, onChange, { value })` is on or off. A check mark in its box shows that it is on, so the player does not need to see a colour. Accept or a click changes it.
- `new Slider(label, onChange, { min, max, step, value, width })` has a value from `min` to `max`. Left and right change the value by `step`, and stop at the ends. A press on the track sets the value at the nearest step, and each move of the mouse until the release sets it again. The thumb on the track shows the value.
- `new Choice(label, options, onChange, { selected })` selects one option of a list. It shows the selected option between two arrows, and it is as wide as its widest option. Left and right select the option before or after it. A click on an arrow does the same. The list does not wrap, and an end has no arrow.
- When the player changes a control, Rust sends a change event with the new value. Phi sets the new value on the control and calls `onChange` in the next update step, before `onUpdate()`. Until then, the control keeps its old value. A script can also set `value` or `selected`. This sends a change to Rust, but it does not call `onChange`.
- A slider needs `min` less than `max`, `step` more than 0, and a `value` from `min` to `max`. A choice needs at least one option and a `selected` index of an option. A setter gives an error for other values, and Rust also refuses them.
- `label`, `background`, `color` (the marks that show the value), `onChange` and the values can change at any time. A slider also has `track` for the empty part of its track. `Theme.buttonBackground`, `Theme.sliderTrack` and `Theme.sliderWidth` give the defaults.
- `contrast_report()` checks the box of a toggle and the thumb of a slider against their background, and the fill of a slider against its track, at 3:1. It checks the option and the arrows of a choice at 4.5:1, as body text.

### Text Size

`Settings.textScale` from `phi-engine/settings` is the text size that the player selects, from 1 to 2. All text in the interface grows by this scale, and the layout makes the elements larger for it. A set to a value outside 1 to 2 gives an error, and also a set outside a game step, such as at the top of a module. Rust keeps the scale in `UiViewport`, so it stays when the scripts reload or the scene changes. After a script sets it, `Settings.textScale` gives the new value at once, and `this.ui.viewport.textScale` gives it from the next step.

### Fonts

A text uses the engine font, Hanken Grotesk, or a font file of `[ui] fonts` in `phi.toml`. `font` is a `FontPath`, a path from the `fonts` list of `phi-names.d.ts`, or `null` for the engine font. A misspelt font path is a TypeScript error. With no names file, no font path is valid.

```ts
import { Button, Choice, Text, Theme } from "phi-engine/ui";

Theme.font = "fonts/Exo2-Regular.ttf"; // New texts, button labels and controls use Exo 2.
const title = new Text("GAME OVER", { font: "fonts/Bangers-Regular.ttf", size: 64 });
const version = new Text("v1.2", { font: null }); // The engine font.
const resume = new Button("Resume", () => {}, { font: null });
const size = new Choice("Text size", ["100%", "150%"], () => {}, { font: "fonts/Bangers-Regular.ttf" });
```

- `Theme.font` is the default `font` of a new `Text`, of the label of a `Button`, and of the label of a `Toggle`, a `Slider` or a `Choice`. It is `null` at the start. A change to `Theme.font` does not change the elements that exist.
- The `font` option of a control sets the font of its label. The `font` of a choice also sets the font of its options. `font` can change at any time.
- The `size` of a `Text` is `body`, `heading`, `title` or a letter height in UI units from 18 to 160, such as `64` for a title screen. The letter height is the height of a capital letter, so the capitals of each face have the same height.
- A size outside 18 to 160, or a `font` that is not a `.ttf` or `.otf` path, gives a `RangeError` at the script line, such as `Text.size needs a letter height from 18 to 160 UI units, such as 24. It got 12.`
- Rust checks that `phi.toml` lists the path, before the element changes. An unknown path gives a script error with the paths of `phi.toml` and the nearest path, such as `text 41: phi.toml has no font fonts/Bangrs-Regular.ttf. It has fonts/Bangers-Regular.ttf. Did you mean fonts/Bangers-Regular.ttf?` Phi reads `phi.toml` at start, so restart the game after you add a font.

### Text Outlines

```ts
import { Color } from "phi-engine/math";
import { Text } from "phi-engine/ui";

const INK = new Color(0.05, 0.06, 0.1);
const RED = new Color(1, 0.18, 0.28);
const clock = new Text("02:41", { size: 64, outline: { width: 4, color: INK } });
clock.outline = { width: 6, color: RED }; // A wider red outline.
clock.outline = null; // No outline.
```

- The `outline` of a `Text` is a `TextOutline`, a stroke of the letter shapes under the letters, or `null` for none. The default is `null`. The `width` is in UI units, above 0 and up to 16, and grows with the letters. The outline does not change the layout.
- `text.outline` gives a frozen copy. The text keeps its own copy of the colour, so a later change to the given colour does not change the outline. Set a new outline to change it.
- A width that is not a number in the range, or a `null` colour, gives a `RangeError` at the script line, such as `Text.outline width needs a value above 0 and up to 16 UI units, such as 4. It got 17.` Rust also refuses it.
- `contrast_report()` checks a text with an outline against its outline colour, and not against the background, because the outline is next to each letter. When the text has a background, the report checks it against the outline colour drawn with its alpha over that background, because a semi-transparent outline blends with the background next to the letters.

### Glow

A layer with `bloom: true` draws into the scene before bloom, so its bright pixels glow with the bloom of the scene. The `emissive` of a `Text` in such a layer multiplies its colour, so a value above 1 makes the text glow more and a value below 1 makes it darker.

```ts
import { Layer, Text } from "phi-engine/ui";

const title = new Text("GAME OVER", { size: "title", emissive: 4 });
const hud = this.ui.add(new Layer({ anchor: "center", bloom: true }, [title]));
title.emissive = 1; // The text has its own colour again.
hud.bloom = false; // The layer draws over the scene again.
```

- A bloom layer draws under all layers without bloom. Basic has no bloom, so it draws a bloom layer as a normal layer and ignores `emissive`.
- `emissive` has no effect in a layer without bloom. It is 1 by default.
- `emissive` needs a finite number of 0 or more. Other values give a `RangeError` at the script line, such as `Text.emissive needs a finite number of 0 or more, such as 4. It got -1.`
- `bloom` and `emissive` can change at any time. See [Rendering](RENDERING.md) for the bloom layers and the emissive steps.

### Interface Commands

| Direction | Message | Content |
| :--- | :--- | :--- |
| Script to Rust | `ui_create` | `id`, `parent` (null for a layer), `owner`, `kind` and all the `props` of the kind |
| Script to Rust | `ui_update` | `id` and only the `props` that changed |
| Script to Rust | `ui_remove` | `id`. Rust also removes the children |
| Rust to script | `viewport` in the step data | `width` and `height` in UI units, `scale` and `text_scale` |
| Rust to script | `ui_events` in the step data of the update phase | A list of `{ id, kind: "press" }` and `{ id, kind: "change", value }`. The value is a boolean for a toggle, a number for a slider and an option index for a choice |
| Script to Rust | `set_text_scale` | `scale`, from 1 to 2 |
| Script to Rust | `set_vibration` | `strength`, from 0 to 1 |
| Script to Rust | `set_paused` | `paused`, true or false |
| Rust to script | `paused` and `pause_reason` in the step data | True while the game is paused, and `"game"`, `"focus"`, `"loading"` or null |
| Script to Rust | `quit` | Nothing. Rust ignores it where the host cannot close the game |
| Rust to script | `can_quit` in the step data | True where `Game.quit()` closes the game |
| Script to Rust | `change_scene` | `path`, a path in the project |
| Rust to script | The `end_scene` phase | The first step of the frame after a frame with a `change_scene` command. The scripts destroy all entities and run no other hook |
| Rust to script | `last_device` in the input snapshot | `keyboard`, `mouse` or `gamepad` |

The scripts give positive element IDs from a counter. They are separate from entity IDs. The owner is a number for each component interface. The `props` names are the snake_case names of the properties, such as `corner_radius`. A colour is `[r, g, b, a]`, an offset is `[x, y]` and the options of a choice are a list of strings. The `font` of a text or a choice is a path of `[ui] fonts` or `null`, and the `size` of a text is a token or a number.

Rust checks each interface command. A wrong kind, a property that does not exist, a missing property, a wrong value, a slider with a wrong range or value, a choice with no options or a wrong selection, a text size outside 18 to 160, a font that `phi.toml` does not list, an unknown parent, a parent of another owner, the limit of 4,096 elements and a text scale outside 1 to 2 each give an error. Rust puts the error in the script error and in the log. The other commands of the step still apply.

## Desktop vs. WebAssembly Execution

- **Desktop**: `phi_script` bundles the entry file (`scripts_entry` in `phi.toml`, TypeScript or JavaScript) and the `phi-engine` modules via `bun build --target=browser --format=cjs --banner='"use strict";'` into an embedded QuickJS host (`rquickjs`). It loads the scripts again after each change to a script file. `--format=cjs` and `--banner` need Bun 1.1.30 or later. Before the first bundle, `phi_script` runs `bun --version` one time. A game does not start when Bun is missing or too old, and the error gives the install command or `bun upgrade`. `phi build --web` checks Bun with the same function, so both commands give the same message. When a JavaScript `Error` occurs during bundle evaluation or a component step, Phi reports its name and message. The desktop includes the QuickJS stack when available.

  The desktop game has one file watcher, the `ProjectWatch` system of `phi_engine`. It watches the folder of the entry file and its subfolders, with the same 100 ms delay as for the other project files. A change to a `.ts` or `.js` file in that folder loads the scripts again. A declaration file (`.d.ts`) does not load them. A change to the entry file also loads them, also when it has another extension, for example `.mjs`. If the entry file is a symbolic link, Phi also watches the folder of the target. If the scripts folder does not exist, Phi watches the nearest folder above it, and loads the scripts when the folder appears. An editor can save a file with a rename, and the scripts load again. `ProjectWatch` records each change in `ScriptChanges`, a resource of `phi_script`. The script runtime loads the scripts again when the count of changes is new. Thus a frame with no file event does not read the script files. A failed bundle waits for the next change. A game without a project folder, for example a test, loads its scripts one time.

- **WebAssembly**: the page loads the same bundle with a `<script>` tag, after a small script that sets the CommonJS globals `module` and `exports`. The browser script host (`browser_host.rs`) calls `globalThis.__phiStep` with the same JSON as the desktop, in the same update order. Rust evaluates no code from text, so the page does not need `unsafe-eval`. The scripts load once and do not reload. An uncaught JavaScript exception becomes a script error with its message, and the game stops. Phi catches errors from individual destroy hooks and reports them without stopping the game.

The web loader fetches the project prefabs before startup. It supplies their text by project path with the scene files. The replay state gives the world positions of named 2D and 3D entities.

### The Same Game on Both Targets

A replay gives the same input to the desktop and to a browser. Then it compares the states. CI does this with Lampwarden (`tests/web/replay.spec.ts`). Each of its 218,180 values is equal on both targets. These rules keep the two targets equal:

- **Strict mode.** All the scripts run in strict mode on both targets. The page runs the bundle as a classic `<script>`. A classic script is not strict without a `"use strict"` directive, so the bundle starts with one (the `--banner` option of `bun build`). The modules of the game are ES modules, which are strict, so the bundle keeps their mode. QuickJS also runs the bundle as strict code. A class body is always strict. In the browser, other code is strict only because of the directive. Thus a mistake that strict mode finds stops the game on both targets, also in a function outside a class. For example, a write to a frozen value throws a `TypeError`. A write to a variable that the scripts did not declare throws a `ReferenceError`.
- **Fixed updates from the first update.** A replay gives the input of each fixed update (`ReplayInput::step_fixed`). It starts at the first update of the game. The frame time is different in each browser, so a replay never gives input for each frame.
- **No other steps.** `Time.elapsed` counts the time of all the steps. If a page frame steps the game outside the replay, each value that reads `Time.elapsed` changes. An example is the height of a Gloom (`Math.sin(Time.elapsed * 3 + home.x)`). Thus a test page starts the game with `startStepped`, and the frames of the page do not step it.
- **Math functions can give a different last bit.** QuickJS uses the C library (glibc on Linux) for `Math.sin`, `Math.exp`, `Math.atan2` and `Math.hypot`. V8 uses its own functions. In 100,000 calls, V8 and glibc gave a different last bit in 36% of the `Math.hypot` calls and in 3% of the `Math.sin` calls. Such a difference is about 1e-16 of the value. Rust keeps the values of the scripts as 32-bit numbers, with about 1e-7 of precision. Thus these differences did not change a value in the Lampwarden replay. A game can still get a different result if it adds a very small difference many times. It can also get one if it compares two numbers that are almost equal. `+`, `-`, `*`, `/` and `Math.sqrt` give the same result on both targets.

Each target compiles one script host, so `phi_script` has no host trait. `ScriptSource` names where the scripts come from: `Watched(path)` on the desktop, with hot-reload, and `Page` on the web.

## How Data Moves Between Rust and the Scripts

1. Rust sends the current data of each new entity until a step succeeds. It includes the parent ID, or `null`. A child gets its world transforms on the first read. Rust assigns IDs from each root down, in depth-first child order.
2. The scripts add a new entity once and keep that copy. If a step fails, Rust sends the entity again. The scripts update its tree links and keep its other data, and `entity_updates` gives them the changes that came after the failed step. If an error occurs while the scripts add an entity, they try to add it again in the next step.
3. Rust sends `dead_ids`: the IDs of the entities that left the world without a script despawn, such as those that another tool removed, and of the spawns that it refused for a reason other than physics. It sends them, sorted, until a step succeeds. The scripts keep the set of IDs that Rust has, and destroy only the entities in `removed_ids`, in their despawn order, and then in `dead_ids`, in creation order. If a parent change of a script is pending, Rust confirms the destruction order in the next phase.
4. A 3D rotation moves as the four numbers `[x, y, z, w]` of a quaternion, with no conversion. The scripts send only normalized rotations, because `transform3d.rotation` refuses a wrong value at the set (see "3D Rotations"). Rust also normalizes each rotation that it gets, as a guard. If a rotation has no length, or if a number is too large for a 32-bit number, Rust gives a command error. The entity then keeps its old rotation, and its other values still change.
5. The scripts send an entity back only when one of its values changed. `sdk/runtime/EntityValues.ts` finds these changes. If only transforms changed, the command includes only the changed 2D or 3D transforms. Other changes and incomplete comparisons require a full entity update. It compares only some entities. A change of a transform marks its entity. When `get()` gives a script the engine data of an entity, the runtime compares that entity in each phase from then on. A new entity is compared once. The other entities cost nothing, so a level with many static entities stays fast. There is one exception. When a script adds an entity, the scripts send its full data in the spawn command, and then again in the next update.
6. If a step fails, the scripts retry each queued update with the current values. They combine its fields with new changes. They also resend the interface commands from that step. The runtime also repeats pending spawns, parent changes, destruction and world position commands. The saves and deletes of `SaveFile` do not wait for the next step, because a page has none after a script error. Rust gets them with `__phiTakeSaves` directly after the step that failed. The changes of `Settings`, which are the text size, the resets and the saves, do the same, and so do the changes of the master volume and of the volume and the mute of a bus. All other commands from that step do not repeat, such as camera, post-process, scene change, pause, sound, animation, impulse and preload commands.
7. In protocol 35, `world_links` changes which entities use a world pose. On the first read in a phase, `__phiWorldTransform(id)` gives both transforms. A second read uses the same values. Roots still show their current local edits. A removed child keeps its last phase pose for `onDestroy`. This includes a pose from an update that threw an error. The pose also survives a deferred despawn or a failed scene change step. A surviving child shows the pose at the start of the phase until the runtime clears the old link.
8. The runtime sends each `spawn` in parent-first order. It sends `set_parent`, `set_world_position` and `despawn` in call order after all local changes. `parent_updates` corrects a refused parent change and gives the parent changes of other tools. The `set_world_position` command has either `position2d` or `position3d`. After a world move or keep-world parent change succeeds, Rust sends the new local transform in `local_transforms`. The runtime applies each acknowledgment once before it checks for changes from scripts. It then applies `entity_updates` (see "Changes from Other Tools").

9. Rust checks the revisions of the asset server and prefab library before it reads them again. It reuses accepted snapshots while both stay the same. The image size table stays in each step. Rust sends the flat library of ready prefab nodes in `prefabs` after a scene load, script reload or library change. It checks readiness again after each asset server revision. A replacement server can reuse model version numbers. For that reason, Rust also resends ready model nodes after other asset changes. A new instance uses the current model data. Existing instances keep their copied material values and node transforms. A model node expands to its root, imported nodes and primitive children. The runtime receives the replacement library until a step succeeds. The runtime copies the nodes with new local IDs. Each `spawnPrefab` sends one `spawn_prefab` followed by the entity syncs. Rust calls `phi_scene::spawn_prefab` and maps the IDs in node order.

### Animation data

Protocol 30 sends the animator state and model path for each new animated model root. Rust sends the current animator state each phase. It sends the live target path IDs when they change. When the asset server revision changes, Rust refreshes the catalog of clip names, lengths and track IDs. This includes changes to assets outside the catalog. The catalog includes the last good clips during a reload and after a failed reload.

Protocol 33 adds animation layers. The animator state lists `layers` from bottom to top. Each layer has a name, bones, weight and clip state. The catalog gives the node names of each model in `bones`. Scripts send `set_animation_layer` and `stop_animation`. The `layer` field of `play_animation` is `null` for the base.

Protocol 39 adds the `markers` phase after the animation of a fixed step. It runs only when the step passed markers. `marker_events` gives each event with the script `id` of the animator, `name`, `clip`, `clip_file`, `layer`, `time` and `weight`, in the order of the marker pass. Events of a dead animator are left out. The animator data gives `markers`, the sorted marker names of all clips, in new entity data and when they change.

Scripts check `play()` against the catalog and instance targets from the start of the phase before they queue `play_animation`. The command runs before deferred tree changes in that phase. Rust checks it again in the scene command bus. A repeated play rechecks the binding if its asset changed or no previously matched target remains. A rejected animation command does not stop the other commands of that phase. A failed script phase does not send its play commands again.

### Particles data

Protocol 37 sends `particles` in the data of each new entity with `Particles`. It has `effect` (the path), `playing`, `finished`, `tint` (`[r, g, b, a]`) and `emitters`, with the `name`, `emitting` and live particle `count` of each emitter in file order. `playing`, `tint` and `emitting` are the values for the next simulation step, so a command in one phase shows in the next phase. `finished`, `count` and `error` come from the last simulation step. `error` is the first emitter patch that the effect refused, or null. Before the effect file loads, `emitters` is empty.

The `spawn` command takes `particles`, with the fields of the `particles` of a scene file. Rust puts them on the new entity with `SetParticles` and one `SetParticleEmitter` for each emitter patch, so a spawn gets the checks and messages of the RPC methods. A refused command refuses the spawn.

`particles_updates` in the step data has `{ id, particles }` for each known entity whose particles changed since the last step that the scripts accepted. `particles` is `null` when the entity no longer has `Particles`. A new entity gets no update, because its data has its particles. The step after a failed step sends all particles again, also those of a new entity and those that went back.

`rig_updates` in the step data has `{ id, rig }` for each model with a physics rig whose rig changed since the scripts accepted it. Rust leaves the field out when it is empty. `rig` has `model` (the model path), `state` (`off`, `limp`, `powered` or `blending`), `settled` (`phi_ragdoll::is_settled`), `parts`, in the order of the rig file, and `cloth`. Each part has the script `id` of its bone, `bone`, `above` (the index of the nearest part above it, or `null`), `started` (the part is free of the clip, also in a blend) and `kind`, the `Body.kind` of the part. The state is `off` with no started part, `blending` when a part blends back, `powered` when a part is powered, and else `limp`. A failed step sends all rigs again. The step after a `start_ragdoll` or `stop_ragdoll` sends the rig of its model again, also after a refused one. `cloth` is `null` while the cloth plugin is off. Else it has `name` and `enabled` of each piece, in the order of the `cloth` list of the rig. The model node of a prefab has `rig` with `model`, its `parts`, with `node` (the index of the node of the bone), `bone` and `above`, and `cloth`, also for a rig with only cloth. The rig of a new prefab is `off`, with kinematic parts and each piece on. The scripts send `set_cloth` with `id` (the model), `cloth` (the name of the piece) and one of `enabled`, `set` (a `ClothPatch` with the names of Rust, such as `stretch_stiffness`) or `reset: true`, and it goes through `SceneCommand::SetCloth`. The step after a `set_cloth` sends the rig of its model again, also after a refused one. A `set_cloth` of an entity that is gone gives `the scripts cannot change the cloth of unknown entity 12`. The SDK puts the kind of each part on its `Body3D` with no edit command, and a started part can reset its interpolation, as in Rust. `startRagdoll()` and `stopRagdoll()` of [`PhysicsRig`](#ragdolls) change the kinds of the parts in the same way, and send the op.

Scripts send `start_ragdoll` with `id`, `from` (a bone name or `null`) and `strength`, and `stop_ragdoll` with `id` and `blend`. Each command makes one `SceneCommand::StartRagdoll` or `StopRagdoll`, so a script and an agent get the same checks and messages. A script ID that is not a known entity gives `the scripts cannot start or stop the ragdoll of unknown entity 12`. A failed script phase does not send its rig commands again.

Scripts send `set_particles`, `clear_particles`, `set_particle_emitter` and `burst_particles`. They take the arguments of the RPC methods `particles.set`, `particles.clear`, `particles.set_emitter` and `particles.burst` (see [MCP_SPEC.md](MCP_SPEC.md)), with the script ID in `id`. Each command makes one `SceneCommand`. So a script and an agent get the same checks and messages. `set_particles` with `playing: true` plays a finished effect from the start. A stopped effect is finished when all its particles died, so a stop and then a play after that time also start the cycle again, with the bursts at time 0, the prewarm and the duration. A refused command does not stop the other commands of the phase, and a failed script phase does not send its particles commands again.

### Render view data

Protocol 34 sends texture cameras, view layer names and material and sprite texture links in the entity and prefab snapshots. The spawn and sync commands use the same fields. Rust finds the project target IDs and masks before it changes an entity. An invalid target or view layer refuses the command and keeps the previous data.

Each step sends the main camera limits, both cameras and the project view names in `views`. Scripts check the names during the phase. Main camera commands use the scene command bus and accept an optional layer selection.

### Script Protocol Version

When the script bundle loads, the runtime in the package sets the global `__phiProtocolVersion` to its script protocol version. Rust reads this global after the bundle loads. It reads it before the first step, because a runtime of another protocol can fail on the step data. Such a runtime can also send commands that Rust cannot read.

If the versions are different, or if the package sets no version, Rust stops the scripts. A reload with another version also stops the scripts of the old bundle. After a failed load, Rust waits for a script change before it loads the scripts again. The error gives both versions. It tells the developer to run `yarn add phi-engine@<engine version>` or to update phi. Then the developer starts the game again.

In a browser, the page loads the bundle before `start`. The browser script host reads the same global before the first step. A different version gives the `script` error kind, and the game stops.

Change `SCRIPT_PROTOCOL_VERSION` in `crates/phi_script/src/protocol.rs` and `PROTOCOL_VERSION` in `sdk/runtime/protocol.ts` together. Change them when one side can no longer read the data of the other side. For a feature with several stacked cards, change the number in the first card that changes the wire data. The engine and SDK of that feature release together with the same number.

### Physics Data

Import physics data classes from `phi-engine/physics`. Use `entity.get(Body3D)` or `this.get(Collider3D)` to read the data of an entity. The calls give `null` if the data is absent. A bone with a part of a physics rig has a `Body3D` and a `Collider3D`. A script can read them, but a change gives an error. Change the `physics_rig` field of the model (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). The body class and the character class match the dimension of the entity. So a 2D entity has a `Body2D`, and `get(Body3D)` gives `null` for it. An entity without a collider is 2D if it has only a 2D transform. Use `Physics2D.applyImpulse()` with a `Vector2` for a 2D body, and `Physics.applyImpulse()` with a `Vector3` for a 3D body. A call for a body of the wrong dimension gives an error with the name of the correct service. `Physics2D` also has the calls of [Ray Queries](#ray-queries), [Shape Queries](#shape-queries) and [Physics Interpolation](#physics-interpolation).

```typescript
import { Vector3 } from "phi-engine/math";
import { Body3D, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class Crate extends Component {
  override onStart(): void {
    if (this.get(Body3D)?.kind === "dynamic") {
      Physics.applyImpulse(this.entity, new Vector3(0, 2, 0));
    }
  }
}
```

An impulse acts at the centre of mass, so it moves the body and does not turn it. Give a point in the world as the third value to push the body at that point. The body then gets the same velocity, and a point away from the centre of mass also turns it. The point of a ray hit works directly, for example for a shot at an entity with a body:

```typescript
const hit = Physics.intersectRay(muzzle, direction, 50);
if (hit?.entity.get(Body3D)?.kind === "dynamic") {
  Physics.applyImpulse(hit.entity, direction.scale(4), hit.point);
}
```

`Physics2D.applyImpulse()` takes a `Vector2` as the point. A point that is not finite gives an error at the call, such as `Physics.applyImpulse needs a finite point, such as hit.point. It got (NaN, 0, 0).` If the ray hits a collider part, `hit.entity` is the part. Give the entity with the body to `applyImpulse()`, with the same point. A body with `lockRotation` or with no collider does not turn.

Use `body`, `collider2d`, `collider3d`, `characterBody` and `joint` in an entity blueprint. A character needs a collider and cannot have a body. The shape has a `kind` field, for example `{ kind: "sphere", radius: 0.5 }`. Shape sizes and offsets use engine units. Without a shape, a 2D collider is a rectangle with half extents of 1, which covers a sprite with an image. A 3D collider is a box with half extents of 0.5, which covers a cube. An impulse needs a dynamic body and applies on the next fixed step. It is cancelled if the entity is removed, the body is no longer dynamic or its parent transform becomes singular. An impulse under a singular parent is rejected. It does not repeat after a failed script step. Physics validates numeric settings and shapes at the call. Shape and offset values are read-only. To change an offset, clone the vector, change the clone and set the offset to it. To change a shape, make a new shape and set the collider shape to it. An impulse is also cancelled if its target is removed or becomes static during the same script phase.

A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain. All its parts move with that body, but a ray gives the entity of the collider part that it hits. A character uses its own collider for `moveAndSlide()`. Other attached parts still take part in Rapier collisions.

Physics sends changed dynamic poses and velocities before each script phase, as well as the local poses of character bodies under parents. In `onFixedUpdate()`, the transform has the result of the last fixed step. In `onUpdate()`, it has the latest result. `linearVelocity` and `angularVelocity` of a body give the latest velocities. They are copies of two `Vector3` values on a `Body3D`. On a `Body2D`, they are a copy of a `Vector2` and a number in radians per second. The runtime accepts the pose as shared data, so a colour change does not move a body. This also applies to the initial quaternion of a new entity. If Rust rejects a physics spawn, its next step tells the runtime to remove the script copy.


### Carry and Throw a Body

A kinematic body goes where its parent or a script moves it. A body that changes from `kinematic` to `dynamic` keeps the velocity of the last fixed step. So a thrown object flies on with the speed of the hand:

```typescript
import { Body3D } from "phi-engine/physics";
import { Component, type Entity } from "phi-engine/scene";

export class Hand extends Component {
  /** Call it from `onFixedUpdate()`. */
  throwObject(object: Entity): void {
    const body = object.get(Body3D);
    if (!body) return;
    object.setParent(null);
    body.kind = "dynamic";
  }
}
```

- **Move the hand in `onFixedUpdate()`.** Only the motion of a fixed step gives a velocity. A move in another hook is a teleport, and it gives no velocity.
- **The start place.** With a new parent, the object starts at its current world position. If it keeps its parent and the parent moves in the same `onFixedUpdate()`, the object starts at its place before that move, and its own velocity then moves it.
- **A teleport.** Call `resetPhysicsInterpolation()` for the entity that teleports, for example the character with the hand ([Teleport a Body](#teleport-a-body)). The kinematic bodies below it then get no velocity from the jump. A dynamic body on a chain of enabled joints to it goes with it, also with no velocity, so a drone keeps its panels. A body that becomes dynamic before the same physics step starts at the new place with no velocity, also if it leaves its parent. A body that was dynamic before stays where it is.

A body that changes from `static` to `dynamic` starts with no velocity. A body with `lockRotation` keeps its linear velocity and does not turn.

### Teleport a Body

A position edit of a kinematic body or a character in `onFixedUpdate()` is a motion. Physics gives it the speed of the jump, and a crate that touches it at the old place then flies away. Call `Physics.resetPhysicsInterpolation()` after the edit, or the call of `Physics2D`. Physics then treats the edit as a teleport, and the crate stays where it is. An edit of a dynamic body is always a teleport. Call the reset also for it, so that the picture does not show the jump as a motion and the bodies on its joints go with it.

The call accepts these bodies. Each other entity gives an error:

- A moving root body
- A character below a parent
- A dynamic body on an enabled [joint](#joints)

A character does not go with its parent. To teleport a platform and the character on it, move the platform and reset both before the next physics step. The character then keeps its local place, so it still stands on the platform. It gets no velocity from the jump:

```typescript
import { Physics } from "phi-engine/physics";
import { Component, type Entity } from "phi-engine/scene";

export class Lift extends Component {
  /** Call it from `onFixedUpdate()`. The passenger is a character below the lift. */
  returnToStart(passenger: Entity): void {
    this.transform3d.y = 0;
    Physics.resetPhysicsInterpolation(this.entity);
    Physics.resetPhysicsInterpolation(passenger);
  }
}
```

The cloth of a model goes with its followed body in a teleport, with its shape and no speed. The followed body is the first dynamic body or character body at the anchor of the piece or above it, past the kinematic and fixed bodies. With no such body, it is the nearest body at the anchor or above it. A character that respawns thus keeps its scarf on its shoulders, also when its ragdoll starts or stops in the same phase. A model with no body at its anchor or above it, such as a flag on a pole with no body that a script moves, cannot teleport its cloth. The script must turn the piece off and on in the same phase with [`ClothPiece.enabled`](#cloth), so that the piece starts again from its rest shape at the new place.

### Joints

A joint holds the body of an entity to the nearest body above it. Give it in the blueprint of a new entity. This drone has a panel on a hinge at the left edge of the panel:

```ts
import { Vector3 } from "phi-engine/math";
import { Joint3D } from "phi-engine/physics";
import { Component, type Entity } from "phi-engine/scene";

export class Drone extends Component {
  private panel: Entity | null = null;

  override onStart(): void {
    this.panel = this.scene.spawn({
      name: "Panel",
      parent: this.entity, // The drone has a body.
      transform3d: { x: 0.5 },
      body: { kind: "dynamic" },
      collider3d: { shape: { kind: "box", halfExtents: new Vector3(0.5, 0.05, 0.2) } },
      joint: {
        kind: "hinge",
        anchor: new Vector3(-0.5, 0, 0),
        axis: new Vector3(0, 0, 1),
        limitsDegrees: [-80, 10],
      },
    });
  }

  dropPanel(): void {
    const joint = this.panel?.get(Joint3D);
    if (joint) joint.enabled = false;
  }
}
```

The anchor and the axis are in the space of the entity. The angles are in degrees, as in a scene file. An angle or a distance of 0 is the pose of the entity when it spawns.

| `kind` | Free motion | Options |
| :--- | :--- | :--- |
| `"fixed"` | None | |
| `"hinge"` | It turns around `axis`. | `axis`, `limitsDegrees` |
| `"ball"` | It turns in each direction. | `axis` (the y axis if you do not give it), `swingDegrees`, `twistDegrees` |
| `"slider"` | It moves along `axis`. | `axis`, `limits` |

- **Dimension.** A 3D body has a `Joint3D`, and a 2D body has a `Joint2D` with `Vector2` values. 2D has no ball, and a 2D hinge has no axis.
- **Changes.** `get(Joint3D)` gives the joint, or `null`. Set `enabled`, `anchor`, `axis` or a limit to change it. `null` in a limit means no limit. A field that the kind does not have is `null`. A change keeps the rest pose, so the limits keep their zero.
- **Vectors.** `anchor` and `axis` are read-only values. To change one, make a new vector and set the field to it.
- **Errors.** TypeScript refuses an option that the kind does not have. A setter checks its value at the call. A wrong value throws a `RangeError` and changes nothing, such as `Joint3D.swingDegrees: a hinge has no swing_degrees.`
- **The kind.** `kind` is read-only. For another kind, spawn a new entity. An agent can change the kind with [`physics_set_joint`](MCP_SPEC.md#add-and-change-a-joint).
- **A broken joint.** Set `enabled` to `false`. The body then falls or flies on with its velocity. With `true`, the joint holds the bodies again where they are.
- **The two bodies.** The new entity needs a `body`, or `spawn()` throws an error. If no entity above it has a body, Rust refuses the entity at the end of the phase with an error.
- **A physics rig.** The rig owns the joints of its parts. If a script changes one, the error names the `physics_rig` field of the model.

[Joints](ARCHITECTURE.md#joints) in ARCHITECTURE.md tells how physics uses them.

### Ragdolls

[PHYSICS_RIGS.md](PHYSICS_RIGS.md) has the fields of a rig and the rules for a game.

A model with a `physics_rig` has hit boxes on its bones (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). `PhysicsRig` of `phi-engine/physics` starts and stops its ragdoll. Make a key with `PhysicsRig.of(model)` and get the rig from the model entity with `entity.get(key)`. The call gives `null` if the entity has no rig, and an error if its model is another model, as `Animator.of()` does. This enemy is powered for a short time after a hit, and goes limp after a lethal hit:

```ts
import type { Vector3 } from "phi-engine/math";
import { Physics, PhysicsRig, type RayHit } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export const HarrowRig = PhysicsRig.of("assets/models/characters/harrow.glb");

export class HarrowHits extends Component {
  private recover = 0;

  hit(hit: RayHit, push: Vector3, lethal: boolean): void {
    const rig = this.entity.findChild("Body")?.get(HarrowRig);
    if (!rig) return;
    if (lethal) {
      rig.startRagdoll();
      this.recover = 0; // Or the dead enemy gets up again.
    } else {
      rig.startRagdoll({ strength: 0.6 });
      this.recover = 0.4;
    }
    Physics.applyImpulse(hit.entity, push, hit.point);
  }

  override onFixedUpdate(dt: number): void {
    if (this.recover <= 0) return;
    this.recover -= dt;
    if (this.recover <= 0) this.entity.findChild("Body")?.get(HarrowRig)?.stopRagdoll({ blend: 0.3 });
  }
}
```

- `startRagdoll({ strength, from })` makes the parts free of the clip. `strength` is from 0 (limp, the default) to 1 (stiff), so the parts follow the clip with a spring. `from` starts only the part on that bone and the parts below it. A second start adds the parts that have not started and sets the strength on all started parts.
- The started parts are `dynamic` in `Body3D.kind` at once, so `Physics.applyImpulse()` on a part in the same phase moves it. This change is no edit of the part.
- `stopRagdoll({ blend })` blends the started parts back to the clip in `blend` seconds (default 0.2). A stop of a rig that is off changes nothing.
- `ragdoll` is `'off'`, `'limp'`, `'powered'` or `'blending'`, and `settled` is `true` when the rig is limp or powered and each started part sleeps. Both give the state at the start of the script phase, so a start shows in the next phase. A part on a moving lift never sleeps, so a game that removes bodies also needs a timer.
- If the step of a start or a stop throws, Rust does not get the command, and the next phase has the rig and the kinds of its parts as Rust has them.

| Call | Error |
| :--- | :--- |
| `startRagdoll({ strength: 2 })` | `RangeError: PhysicsRig.startRagdoll needs a strength from 0 to 1. It got 2.` |
| `startRagdoll({ from })`, a bone with no part | `RangeError: The rig of assets/models/characters/harrow.glb has no part on neck. It has Hips, Spine02, Head.` |
| `startRagdoll()`, a part below another with no joint | `Error: The part Head has no joint, so this rig cannot start a ragdoll. Add a joint to its part in physics_rig.` |
| `stopRagdoll({ blend: -1 })` | `RangeError: PhysicsRig.stopRagdoll needs a finite blend time of 0 or more seconds. It got -1.` |

A wrong call throws and changes nothing.

### Cloth

[The cloth list](ARCHITECTURE.md#the-cloth-list) has the fields of a piece of cloth.

`rig.cloth(name)` of a [`PhysicsRig`](#ragdolls) gives the piece with that name from the `cloth` list of the rig, as a `ClothPiece` of `phi-engine/physics`. Get the rig with `entity.get(PhysicsRig.of(model))` on the model entity. A rig with only cloth works with only `cloth = true` in `[plugins]` of `phi.toml`. Each call of the rig checks its own plugin, so Rust refuses `startRagdoll()` of that rig with the error of the ragdoll plugin. TypeScript checks the name. `ClothName<M>` from `phi types` has the piece names of model `M`, so a misspelt name is a TypeScript error. A JavaScript game has no names file, so it gets the error of the call.

A respawn needs no cloth call. The cloth goes with the body of the character in the teleport (see [Teleport a Body](#teleport-a-body)):

```ts
import type { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class Respawn extends Component {
  moveTo(at: Vector3): void {
    this.transform3d.position = at;
    Physics.resetPhysicsInterpolation(this.entity);
  }
}
```

A cutscene turns the tail of the hero off, so the tail follows the clip, and turns it on again at the end:

```ts
import { PhysicsRig } from 'phi-engine/physics';

export const HeroRig = PhysicsRig.of('assets/models/hero.glb');
```

```ts
import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';

export class Cutscene extends Component {
  begin(): void {
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (tail) tail.enabled = false;
  }

  end(): void {
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (tail) tail.enabled = true;
  }
}
```

- `enabled` turns the piece off and on. A piece that is off has no soft body, and its bones follow the clip. A piece that comes on starts again from its rest shape at the current place of the model. Each write sends a change, also a write of the same value. So `enabled = false` and then `enabled = true` in one phase start the piece again at the new place, for example after a teleport of a model with no body.
- `set(patch)` changes the values of the piece and keeps its particles where they are. `ClothPatch` has `stretchStiffness` and `bendStiffness` (above 0 up to 1), `damping` (0 or more), `mass` (above 0, in kilograms, for the whole piece) and `mask` (the layers of `phi.toml` that the piece collides with). A value that is not in the patch keeps its current value. The values stay until `reset()`, also while the piece is off. An empty patch changes nothing.
- `reset()` gives the piece the values of the rig file again.
- `enabled` gives the state at the start of the script phase, as the getters of `Animator` do. So a write shows in the next phase.
- A change goes to Rust at the end of the script phase. A piece of a prefab that a script spawns in the same phase also takes the change.

| Call | Error |
| :--- | :--- |
| `rig.cloth('tail_c')` | `RangeError: The rig of assets/models/hero.glb has no cloth tail_c. Did you mean tail_a?` |
| `rig.cloth('cape')` | `RangeError: The rig of assets/models/hero.glb has no cloth cape. It has tail_a, tail_b.` |
| `rig.cloth('tail_a')`, a rig with no cloth list | `RangeError: The rig of assets/models/hero.glb has no cloth tail_a. Give its model placement a physics_rig with a cloth list.` |
| `set({ stretchStiffness: 0 })` | `RangeError: ClothPiece.set needs a stretchStiffness above 0 up to 1. It got 0.` |
| `set({ damping: NaN })` | `RangeError: ClothPiece.set needs a damping of 0 or more. It got NaN.` |
| `set({ mass: 0 })` | `RangeError: ClothPiece.set needs a mass above 0 in kilograms. It got 0.` |
| `set({ stiffnes: 1 })` | `TypeError: ClothPiece.set does not know the option 'stiffnes'. Did you mean 'stretchStiffness'?` |
| `set({ mass: '1' })` | `TypeError: ClothPiece.set needs mass as a number. It got string.` The same form for `null`. |
| `set({ mask: ['wrold'] })` | `RangeError: ClothPiece.set has an unknown layer wrold. Did you mean world?` |
| `piece.enabled = 1` | `TypeError: ClothPiece.enabled needs a boolean. It got number.` |
| `rig.cloth('tail_a')` with the cloth plugin off | `Error: PhysicsRig.cloth needs the cloth plugin. Set cloth = true in [plugins] of phi.toml.` |

A wrong call throws and changes nothing.

### Character movement

Use a character body with a collider and no separate body. An entity with a 2D collider has a `CharacterBody2D`, and an entity with a 3D collider has a `CharacterBody3D`. `get()` with the class of the other dimension gives `null`, as it does for `Body2D` and `Body3D`. The safe margin must be positive. The maximum floor angle is from 0 to Math.PI / 2. Set its world-space `velocity` and call `moveAndSlide()` in `onFixedUpdate()`. The script adds gravity. A parent does not move the character. Rust converts the world movement result to its local transform.

A corner can come nearer to the character than the safe margin, but it does not go into the character. If the character is in a collider at the start of the call, the call first moves it out, by at most a quarter of its height. The push goes along another collider, and it never goes through it. A dynamic body that slides against a character can thus push the character away. Use boxes for large floors and walls, or rectangles in 2D. A character can go into a floor of another shape, such as a polygon, a cylinder, a capsule or a sphere, when that shape is very large. In the tests, this started at a half size of 100 units for a 2D polygon and at a radius of 100 units for a 3D cylinder. Divide such a floor into smaller shapes.

```typescript
import { CharacterBody3D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class Player extends Component {
  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody3D);
    if (!body) return;
    if (!body.isOnFloor()) body.velocity.y -= 9.81 * dt;
    body.velocity.z = -3;
    body.moveAndSlide();
  }
}
```

`CharacterBody2D` has the same calls and rules. Its velocity, normals and hit points are `Vector2` values, and up is (0, 1). A platformer player has a capsule `collider2d`, the action `jump` and the axis `move_x`:

```typescript
import { Input, Press } from "phi-engine/input";
import { Vector2 } from "phi-engine/math";
import { CharacterBody2D, Physics2D } from "phi-engine/physics";
import { Camera } from "phi-engine/render";
import { Component, type Entity } from "phi-engine/scene";

export class PlatformPlayer extends Component {
  public speed = 6;

  public jumpSpeed = 9;

  public gravity = 24;

  public coins = 0;

  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody2D);
    if (!body) return;

    const jumps = body.isOnFloor() && Input.action("jump", Press.WasPressed);
    const vertical = jumps ? this.jumpSpeed : body.velocity.y - this.gravity * dt;
    body.velocity = new Vector2(Input.axis("move_x") * this.speed, vertical);
    body.moveAndSlide();
  }

  override onTriggerEnter(other: Entity): void {
    if (other.tag !== "coin") return;
    this.coins += 1;
    other.destroy();
  }

  override onUpdate(_dt: number): void {
    const position = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
    Camera.set2D(position.x, position.y, { halfHeight: 8 });
  }
}
```

A character that stands on a kinematic body, such as a moving platform, moves with it, as in Godot. The first `moveAndSlide()` of each step adds the motion of the platform, also when the velocity of the character is zero. Move the platform in `onFixedUpdate()`. A change in another hook is a teleport, so it does not carry a character. The rules are:

- **`velocity` stays the velocity of the script.** It does not include the motion of the platform. A platform that turns moves the character along the circle, but it does not turn the character.
- **The motion is the motion of the platform in the last step.** Thus the order of the scripts of the platform and the character has no effect. When the platform starts or stops, the character follows one step later.
- **A character that leaves the platform gets its velocity one time.** This occurs when a move ends with no floor and no wall, for example after a jump or a walk over the edge. A jump from a platform that goes down is thus lower. A script that sets `velocity.x` in each step, as `PlatformPlayer` does, replaces the sideways part in the next step.
- **Other colliders stop the character.** A wall or a ceiling that the platform carries the character into is a hit of the move. It does not change `velocity`.
- **A teleport ends the hold.** The platform also lets go when it is destroyed or gets another body kind, and when the character becomes floating. Each edit of the position of the character by a script is a teleport. When the script of a platform moves it to another place in `onFixedUpdate()`, for example back to its start, call `Physics.resetPhysicsInterpolation()` for the platform (or the call of `Physics2D`). Without the call, the jump is a motion, and the character gets it.
- **The ground snap must reach the change of the platform motion in one step.** With the default `floorSnapLength` of 0.1 and 60 steps each second, a lift can start down at almost 6 units each second, or turn from almost 3 up to 3 down. Use a larger value for a lift with a larger change.
- **One floor carries the character.** When the character stands on two floors of the same height, the physics engine selects one of them.

A lift can crush a character against a ceiling. The character then stays below the ceiling, the lift goes into it, and `isOnFloor()` and `isOnCeiling()` are both `true`. The engine does nothing more, so a script decides what a crush does:

```typescript
body.moveAndSlide();
if (body.isOnFloor() && body.isOnCeiling()) this.entity.destroy();
```

A character that pushes a flat wall does not drift along it. A character that walks straight at the exact middle of a round obstacle can stay there, because the walk has no part to a side. Give an enemy a direction around an obstacle if it must always arrive.

A 2D character can turn around with a negative x scale, as [Fixed-Step Physics](ARCHITECTURE.md#fixed-step-physics-phi_physics) tells for colliders.

Set the limits on the character before a move. Distances use engine units.

```typescript
body.maxStepHeight = 0.3;
body.minStepWidth = 0.1;
body.floorSnapLength = 0.1;
body.floorMaxAngle = Math.PI / 4;
```

A snap length of zero disables ground snap. Ground snap can follow a small drop while the player moves down or along the floor. It does not apply during a jump.

A character that walks into a step takes it, at each speed, angle and step rate. A step height of zero disables automatic steps. The rules are:

- **The step must have a place for the character.** The step is not higher than `maxStepHeight`, with `safeMargin` as the tolerance. The way up is free, and the character can stand on the floor at `minStepWidth` further on, straight into the step. If one of these is not true, the step is a wall.
- **A step that the character takes is not a wall.** `isOnWall()` is `false`, `isOnFloor()` is `true` and the character keeps its horizontal velocity. In a jump, `isOnFloor()` stays `false`. `getSlideCollision(index)` still gives the hit, so a script can find the step there.
- **A slow character goes a little further at the step.** A walk that is shorter than the gap between the character and the step goes forward by up to two times `safeMargin`, one time for each step. This does not occur in a jump.
- **A large round character needs a larger `minStepWidth` for a high step.** Its side touches the edge of the step first, and at `minStepWidth` further on it is still on the edge. The surface there must not be steeper than `floorMaxAngle`. With the default values, this is the limit for a circle or a sphere with a radius of 0.5 at a step of 0.3, so it does not always take the step. Use 0.15 for this character. A larger value also needs a deeper ledge.

The call moves the current script position, including a teleport earlier in the step. It removes the part of the velocity into a ceiling. A wall is a surface that is steeper than `floorMaxAngle` and is not a ceiling or a step that the character takes. On a wall, the call keeps the vertical velocity and removes only the horizontal part into the wall, as Godot does with `floor_block_on_wall`. Thus a character does not climb a steep slope, and it slides down a steep slope with the speed of its fall. When a move touches two or more walls and no floor, and the sum of the wall normals is in `floorMaxAngle`, the sum is the floor normal, as in Godot. Thus a character can stand in a V of two steep slopes. When the move touches the floor and the velocity does not point up, the call sets `velocity.y` to 0 and keeps the horizontal velocity, as Godot does. The entity position and velocity change before the call returns.

`isOnFloor()`, `isOnWall()` and `isOnCeiling()` give the result of the last call. `getFloorNormal()` and `getWallNormal()` give the surface normals, or a zero vector. Use `getSlideCollisionCount()` and `getSlideCollision(index)` to read the hits. Each hit has the entity, point and normal. A bad index gives `null`.

A body that a joint joins to the character is not in the way of the character. The call does not see it, so it is no wall, no floor and no moving platform. This is not true for a joint with `enabled` set to `false`. A ray or a shape cast still finds the body.

A new character joins physics at the next sync. Calls outside the fixed update hook or before the character joins physics give a script error, such as `CharacterBody2D.moveAndSlide works only in onFixedUpdate.` A call after `destroy()` gives `CharacterBody2D.moveAndSlide needs a live character.`, with the name of the class. The move of a failed script phase does not go into physics in that step. The scripts keep the new position and send it again with the next step, as for each other change (see [How Data Moves Between Rust and the Scripts](#how-data-moves-between-rust-and-the-scripts)).

A top-down or flying character has no floor. Set `motionMode = 'floating'` on it, or `"motion_mode": "floating"` in the scene file. The default is `'grounded'`. A floating character follows `_move_and_slide_floating` of Godot. Each surface that it hits is a wall, and the call does not change its `velocity`. A hit less than 15 degrees plus 0.01 rad from straight on stops the move.

| Rule | `'grounded'` | `'floating'` |
| --- | --- | --- |
| Slides in one call | 20, as in Rapier | 4 in 2D and 6 in 3D, as in Godot |
| `isOnFloor()` and `isOnCeiling()` | From the angle of the surface | Always `false` |
| `isOnWall()` | From the angle of the surface | `true` after each hit |
| `velocity` after the call | Changes at a hit | Does not change |
| `floorMaxAngle`, `floorSnapLength`, `maxStepHeight` and `minStepWidth` | Used | Not used. They keep their values. |
| `safeMargin` | Used | Used |
| A moving platform | Carries the character | Only pushes it out |

A change of `motionMode` has no effect on the results of the last call. Thus `isOnFloor()` can stay `true` after a change to `'floating'`, until the next `moveAndSlide()`. A value that is not `'grounded'` or `'floating'` gives an error that names the two modes, such as `CharacterBody2D.motionMode needs 'grounded' or 'floating'. It got "flying".`

### Trigger Events

A 2D or 3D collider with `sensor: true` detects overlaps without applying force. Sensors can detect fixed, kinematic and dynamic colliders. Phi calls `onTriggerEnter(other)` when an overlap starts and `onTriggerExit(other)` when it ends.

```typescript
import { Component, type Entity } from "phi-engine/scene";

export class Pickup extends Component {
  override onTriggerEnter(other: Entity): void {
    if (other.tag === "player") this.entity.destroy();
  }
}
```

A fast dynamic body that crosses a thin static sensor in one step gives an enter and then an exit. If the sensor moves, the fast body needs `ccd` for this.

### Contact Events

Two solid colliders that touch call `onContactEnter(other)`, and `onContactExit(other)` when they part. They do this only if one of the two asks for it with `contactEvents: true` (`contact_events` in a scene file), as `contact_monitor` of Godot does. With the field off on both, the pair gives no contact events and costs nothing more.

```typescript
import { Component, type Entity } from "phi-engine/scene";

export class Bottle extends Component {
  override onContactEnter(other: Entity): void {
    if (other.tag === "bullet") this.entity.destroy();
  }
}
```

- **One of the two bodies must be dynamic.** Two bodies that are static, kinematic or characters give no contact events. A character reads its floors and walls from `getSlideCollision(i)`. A dynamic body that touches a character gives the events.
- **A small gap is a touch.** A contact starts at a gap from 0 to 0.02 units, and it can stay until the gap is about 0.07 units. If an edit of a collider comes when the gap is between the two, the pair can give an exit.
- **A body that rests keeps its contact**, also when it sleeps. It gives no exit until it leaves.
- **A bullet gives its enter.** Phi sweeps a fast dynamic body against the static bodies, and a body with `ccd` against all bodies but other dynamic bodies with `ccd`. Two fast bodies with `ccd` can thus go through each other. The enter can come one step after the hit.
- **Bodies that never touch give no events.** These are two bodies on an enabled joint, two bodies with a collision exception, and a part of a physics rig and the nearest body above its model. If the bodies touch when this starts, they get an exit.
- **A sensor gives only trigger events.** `contactEvents` has no effect on it. A solid collider that becomes a sensor during a touch gives a contact exit and, if they overlap, a trigger enter.
- **An edit of `contactEvents` during a touch** gives an exit when no collider of the pair asks for the events now, and an enter when the first one asks.
- **A new body kind** gives an exit when the pair has no dynamic body now, and an enter when it has one again.

### Rules of Trigger and Contact Events

These rules are the same for both kinds of events.

- After the fixed step, Phi calls the hook of both entities. Each hook receives the other entity. Phi skips an entity that is destroyed before its callback. If the first of the two destroys itself, the second still gets its call, and `other.isAlive` is `false` at the latest after the step. A step with no events calls no physics script phase.
- The layers and masks of the two colliders must match.
- An event goes to the entities that have the colliders. A child collider thus gives its own events, and the body above it gets none for it. The colliders of one body give no events to each other. A child that goes to the body that it touches gives an exit.
- Phi sorts the events of each dimension in a step by kind (trigger enter, trigger exit, contact enter, contact exit), then by the entity indices.
- A new size, another edit of a collider, a new parent or a teleport gives no event if the pair still touches after it. If the pair does not touch then, it gives an exit.
- If a collider is removed and its entity stays, both entities receive the exit.
- When a script destroys an entity, or the parent of an entity, no entity gets an exit or a later event for it, also when the destroy waits for the end of the step. Unity does the same. This is also true when the script phase of the destroy fails. Rust then still has the entity in the physics step, and the next script phase sends the despawn again.

A script that keeps its partners must thus look for the destroyed ones. A counter of enters and exits stays too high after a destroy.

```typescript
import { Component, type Entity } from "phi-engine/scene";

export class PressurePlate extends Component {
  private readonly touching = new Set<Entity>();

  override onContactEnter(other: Entity): void {
    this.touching.add(other);
  }

  override onContactExit(other: Entity): void {
    this.touching.delete(other);
  }

  isPressed(): boolean {
    for (const other of this.touching) {
      if (!other.isAlive) this.touching.delete(other);
    }
    return this.touching.size > 0;
  }
}
```

Phi poses the clips of a fixed step after `onFixedUpdate()` and before the physics step. So a trigger or contact hook sees the bones and the clip clocks of its step, and a collider on a bone attachment is at the bone pose of the step. A kinematic body below a bone attachment moves with its speed, so it pushes bodies. A `play()` in such a hook starts its clip in the next fixed step, because the clock of this step has run. The markers that the old clip passed in this step still arrive. A clip pose replaces a write to a bone that the clip moves. A write in `onFixedUpdate()` therefore has no effect, and a write in such a hook stays until the clip pose of the next step. See [ADR 0025](adr/0025-ragdolls-are-an-opt-in-plugin.md).

### Ray Queries

`Physics.intersectRay(from, direction, maxDistance, options)` gives the first 3D hit or `null`. `Physics2D.intersectRay()` does the same in 2D, with `Vector2` values. The hit is a `RayHit` in 3D and a `RayHit2D` in 2D. It has the entity, point, surface normal and distance. The direction does not need a length of one.

```typescript
import { Vector3 } from "phi-engine/math";
import { Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class WallProbe extends Component {
  override onFixedUpdate(): void {
    const hit = Physics.intersectRay(
      this.transform3d.position,
      new Vector3(0, 0, -1),
      5,
      { exclude: [this.entity] },
    );
    if (hit) this.transform3d.position = hit.point;
  }
}
```

This probe finds the ground below a 2D entity.

```typescript
import { Vector2 } from "phi-engine/math";
import { Physics2D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class GroundProbe extends Component {
  override onFixedUpdate(): void {
    const from = this.transform2d.position;
    const hit = Physics2D.intersectRay(from, new Vector2(0, -1), 5, {
      exclude: [this.entity],
    });
    if (hit) this.log(`The ground is ${hit.distance} below.`);
  }
}
```

Each service finds only the colliders of its own world. A 2D query never finds a 3D collider, and a 3D query never finds a 2D collider. This is not an error, because a query has no body of one dimension.

The optional `mask` selects layer names from `phi.toml`. Omit it to query all layers. An empty mask selects none. The optional `exclude` list leaves out entities. Set `includeSensors: true` to query sensors too. Sensors are off by default.

Queries work in all script phases. They see the physics state and scene edits from before the phase. A script spawn, move or removal in this phase appears in the next phase. A layer name that is not in the project, a zero direction or a non-finite value causes a script error.

### Physics Interpolation

The renderer blends the last two fixed poses of a moving 2D or 3D body. Child entities follow that render pose. The script transform and RPC reads give the authoritative physics pose. Use `Physics.interpolatedPosition(entity)` for a 3D body or `Physics2D.interpolatedPosition(entity)` for a 2D body to follow the shown position, or read `Time.fixedFraction` for the fraction of a fixed step.

```typescript
import { Vector3 } from "phi-engine/math";
import { Physics } from "phi-engine/physics";
import { Camera } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class FollowCamera extends Component {
  override onUpdate(): void {
    const position = Physics.interpolatedPosition(this.entity);
    if (position) Camera.set3D(position.add(new Vector3(0, 4, 6)), position);
  }
}
```

In 2D, a camera that reads `transform2d` moves only at each fixed step, so the picture shakes. Read the shown position:

```typescript
import { Physics2D } from "phi-engine/physics";
import { Camera } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class FollowCamera2D extends Component {
  override onUpdate(): void {
    const position = Physics2D.interpolatedPosition(this.entity);
    if (position) Camera.set2D(position.x, position.y);
  }
}
```

The position is `null` for an entity without a moving root body of the dimension of the service. A moving root body with a collider and no transform starts at the origin. Child interpolation belongs to the world transform pass. After a teleport, call `Physics.resetPhysicsInterpolation(this.entity)` or `Physics2D.resetPhysicsInterpolation(this.entity)` to set both render poses to the new transform. The new render position is available on the next line. The reset also makes physics treat the move as a teleport, even when interpolation is off ([Teleport a Body](#teleport-a-body)). This also applies to the kinematic bodies below the entity ([Carry and Throw a Body](#carry-and-throw-a-body)). A reset for a body of the wrong dimension gives an error with the name of the correct service.

Interpolation is on by default. Set `interpolation = false` in the `[physics]` section of `phi.toml` to turn it off. When off, the call and the renderer give the current world position. A script position edit in the current phase takes precedence. The render pose can be one fixed step behind the simulation when interpolation is on.

### Changes from Other Tools

Rust keeps a copy of the shared data that the scripts last had ([ADR 0018](adr/0018-show-tool-changes-to-scripts.md)). In each phase, it sends each component that another tool changed in `entity_updates`. Other tools are RPC, MCP, the CLI and Rust systems such as animation. The scripts see the change by the next phase:

- If a script did not change that component since Rust last had it, the script copy gets the Rust value. A script write in the same phase applies after it.
- If a script changed the component and Rust does not have that change yet, the script value stays and the scripts send it. So for one component, the later writer in frame order wins.
- A tool change and a script change to two different components both stay.
- If a step fails, the scripts can have its data or not. So for each component and each body pose that Rust sent in that step, it sends the current value until a step succeeds, also when the value went back. A script change from the failed step stays, also a script move of a body.
- If a script sets its old value again, the scripts send it. For example, the scripts last had an x value of 0, and another tool changes it to 3. If a script sets x to 0, x is 0 in Rust.

Protocol 36 sends the 2D and 3D transforms, sprites, meshes, texture cameras, view layers, point lights, spot lights, bodies, colliders and character bodies in `entity_updates`. Rust compares each of them as one part. When a part changes, the update lists its key in `changed`. A render part also gives all render data of the entity, and a physics part gives all physics data. A body pose is not a change, because the scripts get it in `body_poses` or `body_poses_2d`. A NaN value in a render or physics part is not equal to itself, so Rust sends that part again in each phase until the value changes.

Protocol 51 sends the parent changes of other tools in `parent_updates`. Rust keeps the child list of each parent that the scripts last had, and compares it with the world in each phase. An update has the `id` of the entity, its `parent` (`null` for a root) and `after`, the child before it (`null` for the first child). Rust sends only the children that have another parent or another place, so a game with no parent change of a tool sends no extra data. A new entity has its parent in its own data. After a failed step, Rust sends the current links of that step again until a step succeeds. It then sends the links of that good step one more time, with those of its `setParent` calls, because the runtime joined two sets of changes and its tree can be different from the tree in Rust. The runtime first clears the changed links and the links of the `setParent` calls that Rust does not have yet, because an old link can make a cycle with a new one. Then it sets the new links, and then it applies these `setParent` calls again, so a script change stays. If a `setParent` call would make a cycle with a tool change, Rust refuses it and the scripts get the parent in Rust by the next phase. Rust gets all spawns of a phase before the `setParent` calls. So after a good step, the runtime puts the children that a script moved after the children that it spawned.

Protocol 50 adds the key `hidden`. The update has `"hidden": true` when the entity has `Hidden`, and no `hidden` field when it lost it. The new entities and the prefab nodes have the same field, also only when it is `true`. The scripts send `hidden` with `true` or `false` in a `sync_entity` only when a script changed `visible`. So a game that does not use it sends no extra data. Rust applies `hidden` also when it refuses the other values of the same command.

Protocol 49 gives the 3D transform of some bones only when a script reads it. Such a bone has a `ClipPose` and no body, as a free bone of cloth has ([ADR 0018](adr/0018-show-tool-changes-to-scripts.md)). Its transform is not in `entity_updates`. `local_reads` lists these entities in each phase, and Rust leaves out an empty list. The first read or write of a field of the `Transform3D` of such an entity in a phase calls `__phiLocalTransform(id)`, which gives the transform at the start of the phase as JSON, or `null`. The value replaces the script value with the rule of `entity_updates`, so a script change that Rust does not have yet stays. A `Transform3D` that a script keeps from an earlier phase also gets the value. A new `Transform3D` for such an entity and the compare of the flush read first, so the flush sends only the changes of the scripts. When Rust stops posing the bone, it sends the transform in `entity_updates`, also if the transform did not change. A bone that Rust removed, and each bone at the end of a scene, gives the transform of the last successful step, and the runtime reads it before it removes the entity.

The script copy keeps the object that `get(Type)` gave. When another tool changes the values of a sprite, mesh, light, texture camera, view layer, body, collider or character body, the same component object gets the new values. A nested value, such as the `color` of a sprite, is a new object, so keep the component and not the nested value. When another tool removes the component, `get(Type)` gives `null`, and a kept object keeps its old values. When another tool changes the dimension of an entity, `get(Type)` gives a new body or character body of the other class. The kept object of the old class then keeps its old values, as after a removal.

If the SDK refuses a render value of a new entity, that component is `null` in the scripts. The entity gets its other components, and Rust keeps the refused value. This is also true for the nodes of `spawnPrefab`. The phase reports a lifecycle error that names the entity and the component, and the other scripts continue. If the SDK refuses a value from another tool, for example a light bias that is not finite, that component keeps its script value. The other components of the update still change, and the phase reports a lifecycle error that names the entity and the component. Rust keeps the tool value and does not send it again until it changes. A NaN value is the exception, because Rust sends that part again in each phase, so the phase reports the error again each time. A later script change to that component sends the script value to Rust. A transform update replaces that transform and keeps edits to other components. A full update can replace all shared data of the entity. If Rust refuses an individual render command, a later move does not retry that render edit. Correct the rejected field and send the change again.

### Add a Field That Scripts Can Change

1. Add the field to its engine component. Give a new engine data class a private type-only member. Include the class in `EngineData`, its module exports and `RuntimeEntity.get()`. Add its data to the runtime and Rust wire types. If a blueprint can set the field, make sure that `spawn()` copies it.
2. Add the field to `sdk/runtime/EntityValues.ts`. If an API other than `get()` gives scripts the data, make it call `watchEntity` of the runtime, or flush does not find the changes.
3. Add it to `EntityChanger.ts` and to `fields()` in `entity_sync.rs`. Use the same order in both files. The test changes each field separately. It checks only the data from the scripts to Rust, so also test the data from Rust to the scripts.


### Shape Queries

Use `Physics.castShape(shape, from, direction, maxDistance, options)` to move a 3D shape through the query snapshot. Use `Physics2D.castShape()` with a 2D shape and `Vector2` values in 2D. The call gives the first hit or `null`. The distance is how far the shape moves, and the point and normal belong to the surface that it hits. If the shape starts in a collider, the distance is 0. For large floors and walls, use boxes, or rectangles in 2D. The distance to another large shape, such as a polygon or a cylinder, is less precise at a flat angle. In the tests, at 10 degrees, the error was up to 0.014 units at a half size of 20, and up to 0.14 units at a half size of 100.

```typescript
import { Vector3 } from "phi-engine/math";
import { Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class CameraArm extends Component {
  override onUpdate(): void {
    const pivot = this.transform3d.position;
    const direction = new Vector3(0, 0, 1);
    const hit = Physics.castShape(
      { kind: "sphere", radius: 0.2 },
      pivot,
      direction,
      5,
      { exclude: [this.entity] },
    );
    const distance = hit?.distance ?? 5;
    this.log(String(distance));
  }
}
```

`Physics.intersectShape(shape, position, options)` and `Physics2D.intersectShape(shape, position, options)` give the unique entities that overlap the shape in entity index order. All these calls use the ray options for masks, exclusions and sensors. Shapes use the same typed sizes as colliders and have no rotation.

This bomb finds each 2D entity in a circle.

```typescript
import { Physics2D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class Bomb extends Component {
  explode(): void {
    const blast = { kind: "circle", radius: 2 } as const;
    const hits = Physics2D.intersectShape(blast, this.transform2d.position, {
      exclude: [this.entity],
    });
    for (const entity of hits) entity.destroy();
  }
}
```


## Spot Lights

A script can add a spot light to a scene. A spot light points along its local negative Z axis. The two cone half-angles are finite numbers in radians. The angles must satisfy 0 <= inner <= outer <= pi/2. A wrong angle throws a `RangeError` at the call. Its range is in world units. Intensity has the same units and distance falloff as a point light.

```ts
import { Color, Quaternion, Vector3 } from "phi-engine/math";
import { Component, SpotLight } from "phi-engine/scene";

export class Lamp extends Component {
  override onStart(): void {
    const entity = this.scene.spawn({
      transform3d: { y: 3, rotation: Quaternion.fromAxisAngle(new Vector3(1, 0, 0), -Math.PI / 2) },
      spotLight: {
        color: Color.White,
        intensity: 8,
        range: 6,
        innerAngle: 0.25,
        outerAngle: 0.5,
      },
    });
    const light = entity.get(SpotLight);
    if (light) {
      light.range = 8;
    }
  }
}
```

A component can also read and change `this.get(SpotLight)`. On Full and Standard, set `shadows` to true to cast shadows. It defaults to false.

```ts
const light = this.get(SpotLight);
if (light) {
  light.shadows = true;
  light.shadowDepthBias = 0.02;
  light.shadowNormalBias = 1.8;
}
```

The bias setters reject non-finite values at the call. The bias fields are also optional in the spot light of a scene spawn.

Use `get(Type)` on an entity or component to read its `Sprite2D`, `Mesh3D`, `PointLight` or `SpotLight`. The result has the specified type, or is `null` when the data is absent. Read and change transforms directly with `transform2d` and `transform3d`. Use `getComponent()` for script components.

## Scene Post-Process Settings

Set the tone map and vignette from a component:

```ts
import { Component } from 'phi-engine/scene';
import { PostProcess } from 'phi-engine/render';

export class TonePicker extends Component {
  override onStart(): void {
    PostProcess.set({ tonemap: 'pbr_neutral', vignette: 0 });
  }
}
```

The choices are `aces` (the default), `pbr_neutral` and `tony_mc_mapface`. The call throws an error for any other choice. A vignette strength of zero disables edge darkening. Use a non-negative number that stays finite as a 32-bit float. Invalid strengths give a `RangeError` at the call.

Pass an object with fields from `PostProcessPatch`. An unknown field or a different input type gives an error at the call. To change one setting, pass only that field.

## Point light shadows

Set the fields on a point light to change its shadow settings during play:

```ts
const light = this.get(PointLight);
if (light) {
  light.shadows = true;
  light.shadowDepthBias = 0.08;
  light.shadowNormalBias = 0.6;
}
```

The same fields are optional in the point light of a scene spawn. Full and Standard draw the shadows. Basic ignores the shadow settings.

### Shadow caster layers of a light

`shadowCasterLayers` on `PointLight` and `SpotLight` gives the view layers whose meshes cast a shadow from this light. It takes `'all'` (the default) or a list of view layer names from `[render] view_layers` in `phi.toml`. An empty list casts no shadow. The [Shadow caster layers](RENDERING.md#shadow-caster-layers) section of RENDERING.md tells how this works with `not_shadow_caster`.

```ts
const lamp = this.get(PointLight);
if (lamp) {
  lamp.shadowCasterLayers = ['default'];
}
```

The field is also optional in the point light and spot light of a scene spawn. An unknown name throws an error. The error gives the known names, and the light does not change. A change to another field of the light keeps the layers.


### Sky and sky light

`Environment.set(patch)` takes an `EnvironmentPatch`. A missing field keeps its value.

```ts
import { Environment } from 'phi-engine/render';
import { Color, Vector3 } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';

class Rift extends Component {
  override onStart(): void {
    Environment.set({ skyLightIntensity: 0.8, skyLightRotation: Math.PI / 6 });
  }

  turnTowardsTheSun(): void {
    Environment.set({ skyTurn: 1.2 });
  }

  open(): void {
    Environment.set({
      sky: {
        material: 'assets/materials/storm-sky.mat',
        params: { starDensity: 0.7, planetDirection: new Vector3(0, 1, 0), tint: Color.White },
      },
    });
  }

  close(): void {
    Environment.set({ sky: 'gradient' });
  }

  lightFromPhoto(): void {
    Environment.set({
      skyLightFile: {
        diffuse: 'assets/sky/storm-diffuse.ktx2',
        specular: 'assets/sky/storm-specular.ktx2',
      },
    });
  }
}

registerComponents({ Rift });
```

- `sky` is `'gradient'` or a `SkyMaterial`, `{ material, params }`. `'gradient'` draws the sky colours of the scene. A sky material replaces the whole sky, as `environment.sky` in a scene file does.
- `material` is a `SkyMaterialPath`. `MaterialPath` in `phi-engine/assets` gives the `.mat` paths of `phi-names.d.ts`, and `SkyMaterialPath` gives only the materials with `"kind": "sky"`. A misspelt path or a mesh or screen material as the sky is a TypeScript error. With no names file, no material path is valid.
- `params` sets the values of the shader params. A param that is not in the patch keeps the value of the material file. A value is a number, a `Vector2`, a `Vector3`, a `Color`, an image path or `{ renderTexture }`.
- The call checks the sky before it sends the patch. A sky that is not `'gradient'` or an object, a param that is not finite or has no value form, or a material that is not a `.mat` path throws a `RangeError`, for example `Environment.set sky.params.starDensity needs finite numbers. It got NaN.` An unknown key of the patch or of the sky throws a `TypeError` with the nearest key, for example `Environment.set sky does not know the option 'parms'. Did you mean 'params'?` A refused patch changes nothing.
- The engine checks the material again. A mesh material as the sky gives `environment.sky: assets/materials/stone.mat is a mesh material. The sky needs a material with "kind": "sky".`
- Preload a sky material with `Assets.preload(['assets/materials/storm-sky.mat'])` before the change, so that the new sky draws in its first frame.
- `skyLightFile` is a `SkyLightFile`, `{ diffuse, specular }`, or `null`. The two cubes light the meshes in place of the cubes that Phi draws from the sky, as `environment.sky_light_file` in a scene file does (see "The sky light file" in [RENDERING.md](RENDERING.md#the-sky-light-file)). `null` removes the file. Each path is a `CubeMapPath`, a `.ktx2` file from the `cubeMaps` list of `phi-names.d.ts`. A misspelt cube path is a TypeScript error. With no names file, no cube path is valid.
- The call checks the file before it sends the patch. A value that is not an object or `null`, or a path that is not a named `.ktx2` file in the assets folder, throws a `RangeError`, for example `Environment.set skyLightFile.diffuse needs a cube path, such as assets/sky/storm-diffuse.ktx2. It got "assets/images/sky.png".` An unknown key throws a `TypeError` with the nearest key.
- Preload the cubes with `Assets.preload(['assets/sky/storm-diffuse.ktx2', 'assets/sky/storm-specular.ktx2'])` before the change. A cube that has not loaded, or that cannot load, leaves the drawn cubes.
- `skyTurn` turns the sky and its light about world Y, in radians, as `environment.sky_turn` in a scene file does (see "The turn of the sky" in [RENDERING.md](RENDERING.md#the-turn-of-the-sky)). A positive turn is counter-clockwise seen from above. A sky shader gets its ray and its sun in the space of the sky, so a sun that the shader draws stays on the scene sun. A change of the turn draws the sky light of a sky material again. So a turn in each frame, for example for slow clouds, costs that redraw in each frame. On lavapipe at 640 x 360, a sky material goes from about 18 to 7 fps on Full and from about 69 to 18 fps on Standard. A turn of the gradient or of a sky light file costs nothing.
- `skyLightIntensity`, `skyLightRotation` and `skyTurn` must be finite numbers that fit a Rust `f32`. A value that is not, such as `NaN`, throws a `RangeError`, for example `Environment.set skyTurn needs a finite number, such as 0.5. It got NaN.` The intensity controls the sky light contribution on Full and Standard; zero disables it. Rotation tilts the procedural gradient about world X in radians. Basic keeps the ambient light.
- Phi 0.11 and older called `EnvironmentPatch` `SkyLightPatch`.
