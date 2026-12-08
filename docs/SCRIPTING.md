# TypeScript Component Scripting (`sdk/` & `phi_script`)

Phi Engine uses an **object-oriented Component model** similar to Unity (`MonoBehaviour`) and Godot node scripts. Games do not need a Rust crate: every game is a project folder containing `phi.toml`, `scenes/*.scn`, and TypeScript component classes under `scripts/`.

Each new or changed name of the public script API follows the [script API style guide](API_STYLE.md). The cards of the "Scripts that TypeScript checks" feature move the current API to it.

## Lifecycle Execution Order

| Stage | Frequency | Component Hook | Typical Responsibility |
| :--- | :--- | :--- | :--- |
| `Startup` / spawn | Once per component | `onStart()` | Initial state, spawning starting entities |
| `FixedUpdate` | Fixed 60 Hz (`dt = 1/60`), never while paused | `onFixedUpdate(dt)` | Movement, gravity, collisions, physics |
| `Update` | Every rendered frame. While paused, only on components with `runsWhenPaused` | `onUpdate(dt)` | Camera smoothing, animations, hit-flash, HUD, menus |
| Despawn | Once before removal, also at the end of a scene | `onDestroy()` | Death bursts, dropping loot, cleanup |

Each hook is optional. `Component` has no body for the hooks, so a class that extends `Component` directly must not call a hook on `super`.

`entity.destroy()` sends one `despawn` command. Rust then removes the entity, all its children in the Rust world and their children, with `phi_scene::despawn_tree`. The scripts cannot read the tree yet. A child that Rust added leaves the copy of the scripts in the next step, as an entity that another tool removes.

### Input in Each Phase

`onFixedUpdate()` and `onUpdate()` each see the buttons in their own phase. In `onFixedUpdate()`, `Input.action()`, `Input.actionJustPressed()`, `Input.actionJustReleased()` and `Input.keyDown()` follow the fixed steps. Each press and each release shows in one fixed step, also when a frame has two fixed steps or none. In `onUpdate()`, the same methods follow the frames. Thus use `Input.actionJustPressed()` in the hook that acts on the press.

```ts
import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class Jumper extends Component {
  private vy = 0;

  override onFixedUpdate(dt: number): void {
    // The fixed steps see the press once, so the player jumps once.
    if (Input.actionJustPressed("jump")) this.vy = 8;
    this.vy -= 20 * dt;
    this.transform2d.y = Math.max(0, this.transform2d.y + this.vy * dt);
  }
}
```

Rust computes the button facts of each phase (`InputState::snapshot(phase)` in `phi_input`) and sends them in the `input` part of the step data:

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
  "last_device": "keyboard"
}
```

- `step` is the number of this fixed step. In the frame phase, it is the number of the last fixed step. The first fixed step is 1.
- `down`, `pressed` and `released` follow the fixed steps in the `fixed_update` phase, and the frames in the `update` and `end_scene` phases.
- `pressed_step` and `released_step` are the fixed steps that showed the last press and the last release, or `null`. They are the same in each phase.
- Only a button that was pressed at least once has a record. The SDK reads a missing record as up and never pressed.
- `keys` uses the names of `KeyCode` in `phi_input`, such as `Space` and `Digit1`.

### Pause

The `pause` action pauses a running game and resumes a game that the game paused. Its keys are Escape and Start on a gamepad, unless the game binds `pause` in `phi.toml`. While a modal layer is visible, the `pause` action does not change the pause. Escape is also `ui_back`, so the menu decides what Escape does. Escape does not close the window. A game closes with `Game.quit()` or with the close button of the window.

`Game.pause()` and `Game.resume()` in `phi-engine/game` send a `set_paused` command. Rust applies it after the step, so `Game.paused` changes on the next step. If `onFixedUpdate()` pauses the game, the other fixed steps of that frame do not run. `Game.pauseReason` tells why the game is paused. It is `'game'` after `Game.pause()`, and `null` while the game runs.

The window host pauses the game with the reason `'focus'` when the window or the page loses the focus, or when the player cannot see it. It also releases all keys, mouse buttons and gamepad input, because the window gets no release after it loses the focus. When the window is visible and has the focus again, the host resumes the game. It resumes only its own pause. A game that `Game.pause()` paused stays paused. If a script calls `Game.pause()` during a focus pause, the reason becomes `'game'`, and the game stays paused when the focus comes back. `Game.resume()` ends a pause of each reason. A game that runs with `phi run --rpc` does not pause for focus, so `phi rpc step` and agents can run it while the window is in the background. While its window is hidden, it takes no steps of its own, and `phi rpc step` still steps it.

While the game is paused, Rust runs no `FixedUpdate` and the game time (`Time.elapsed`) does not increase. `Time.delta` still gives the frame time. `onStart()` and `onDestroy()` still run on all components. Only the components with `static runsWhenPaused = true` get `onUpdate()`, so a pause menu must set it, as this example shows. Button callbacks run on all components, also while the game is paused.

```ts
import { Game } from "phi-engine/game";
import { Input } from "phi-engine/input";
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
    if (this.menu.visible && (Input.actionJustPressed("ui_back") || Input.actionJustPressed("pause"))) {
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
- Each component of the old scene gets `onDestroy()` once. An entity that an `onDestroy()` spawns at this time never starts. If an `onDestroy()` throws, the other components still get `onDestroy()`, and the script error gives the first error. A `Scene.change()` in `onDestroy()` at this time does nothing, because the scene already changes. Then Rust removes all entities, also the entities that scripts spawned, and all interface elements. Rust loads the new scene, and the scripts get its entities in the first step of the same frame, as at the start of the game. Thus the first frame of the new scene shows the elements that its `onStart()` makes.
- A pause of the game ends. A focus pause stays, because the window host ends it when the window has the focus again.
- The path must be a relative path in the project, without `..`, to a `.scn` file. Rust checks it with the same rules as `scene.load` in RPC. A path outside the project, a path that does not end in `.scn`, or a path that has no scene, gives a script error, and the scene does not change. For a `.scene.json` path, the error tells you to rename the file to `.scn`.
- The scenes of a project are the `.scn` files in the folder of the entry scene. A scene file is JSON. `phi build --web` puts the same files in the web build. Phi does not read the old `.scene.json` extension. If the folder has a `.scene.json` file, or `entry_scene` in `phi.toml` ends in `.scene.json`, `phi` stops with an error that tells you to rename it to `.scn`.
- The text scale of the player, the input map and the post-process of `phi.toml` stay. The state of the components goes. The scripts do not load again, so the values of module variables stay.
- Lampwarden starts at `scenes/title.scn`. Its `TitleMenu` starts the game scene, and the `PauseMenu` and the dawn, win and loss screens of `NightResult` go back to the title.

## Writing a Component

Import each name from its module of the `phi-engine` package. In this repository, `yarn install` at the root links the package to `sdk/`:

| Module | Exports |
| :--- | :--- |
| `phi-engine/physics` | `Body`, `Collider2D`, `Collider3D`, `CharacterBody2D`, `CharacterBody3D`, `Physics`, `LayerName`, `ColliderLayerOptions` and the collision shape types |
| `phi-engine/scene` | `Component`, `Scene`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` and their types, such as `Entity`, `EntityBlueprint`, `SceneAccessor` and `SceneService` |
| `phi-engine/math` | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color` and the type `EulerOrder` |
| `phi-engine/game` | `Game`, `Time` and the types `PauseReason` and `GameNames` |
| `phi-engine/input` | `Input` and the types `ActionName`, `AxisName` and `InputDevice` |
| `phi-engine/audio` | `Audio`, `SoundName` |
| `phi-engine/render` | `Camera`, `PostProcess` |
| `phi-engine/ui` | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Spacer`, `Theme`, `Settings` and their types, such as `LayerOptions`, `Anchor`, `TextSize` and `Viewport` |

The package root `phi-engine` exports nothing. ESLint refuses an import of the package root and a relative import of the `sdk/` folder. Each module has its own folder in `sdk/`, with one class in each file. The `exports` map in `sdk/package.json` lists only the `index.ts` file of each module, so the runtime in `sdk/runtime/` and the wire types stay internal.

```ts
import { Audio } from "phi-engine/audio";
import { Input } from "phi-engine/input";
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

    if (this.transform3d.y <= 0.86 && Input.actionJustPressed("jump")) {
      this.vy = this.jumpForce;
      Audio.play("jump");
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

Each module except `phi-engine/math` also exports the type of its service, such as `InputService` and `CameraService`. Use them as TypeScript types.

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

Register all component classes in `scripts/index.ts` via `registerComponents({ ... })`, then attach them to entities in `scenes/main.scn` with exported `props` or spawn them at runtime via `this.scene.spawn({ ..., components: [{ type: MyComponent, props: { ... } }] })`.

### Named Values

`phi-engine/math` has these named values: `Vector2.Zero`, `Vector2.One`, `Vector2.Right`, `Vector2.Up`, `Vector3.Zero`, `Vector3.One`, `Vector3.Up`, `Quaternion.Identity`, `Color.White` and `Color.Black`. All scripts use the same object for a named value, so the object is frozen and its type is read-only. A named value never changes:

- A write such as `Vector3.Up.y = 2` is a TypeScript error.
- At run time, a write in a class method throws a `TypeError`, because a class body is always strict code. On the desktop, a write in other code also throws, because the desktop runs the bundle in strict mode. In the browser, a write in other code fails with no error until scripts run in strict mode there (Bug card "Game scripts run in strict mode on the desktop and in the browser").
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
- `transform2d.rotation` stays one angle in radians.

### The Names of the Game

`phi types` writes `phi-names.d.ts` in the project folder. The file holds the actions and axes of `phi.toml`, the engine actions (`pause` and the `ui_` actions), the scene paths and the collision layers. It adds them to the `GameNames` interface of `phi-engine/game` by module augmentation. The `include` of the `tsconfig.json` of the game must list the file, and the game repository commits it.

```ts
// phi-names.d.ts, made by `phi types`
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
  }
}
```

```bash
phi types            # write the file of the project in this folder, if its names changed
phi types my-game    # write the file of the project in my-game
phi types --check    # write nothing, and exit with 1 if the file is missing or out of date
```

Each kind of name is in sorted order, one name on each line, so a diff shows each added or removed name. A kind with no names is `never`. Prettier does not check the file. A project whose scripts entry is a JavaScript file gets no file, because it has no type check.

The SDK calls take these names as types, so TypeScript finds a wrong name before the game runs:

| Type | Module | Names | Calls |
| :--- | :--- | :--- | :--- |
| `ActionName` | `phi-engine/input` | `actions` | `Input.action()`, `Input.actionJustPressed()`, `Input.actionJustReleased()` |
| `AxisName` | `phi-engine/input` | `axes` | `Input.axis()`, `Input.vector()` |
| `ScenePath` | `phi-engine/scene` | `scenes` | `Scene.change()` |
| `LayerName` | `phi-engine/physics` | `layers` | The collider layers and masks in `this.scene.spawn()` |

```ts
import { Input } from "phi-engine/input";
import { Component, Scene, type ScenePath } from "phi-engine/scene";

const TITLE_SCENE: ScenePath = "scenes/title.scn";

export class Walker extends Component {
  public speed = 4;

  override onUpdate(dt: number): void {
    this.transform2d.x += Input.axis("move_x") * this.speed * dt;
    if (Input.actionJustPressed("pause")) Scene.change(TITLE_SCENE);
    // Input.actionJustPressed("jmup") is a TypeScript error, because "jmup" is not an ActionName.
  }
}
```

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

## Interface Elements

`phi-engine/ui` makes HUDs and menus from elements. A `Layer` is the root of a tree. `Row` and `Column` hold other elements. The controls `Button`, `Toggle`, `Slider` and `Choice` hold their label. `Text`, `Bar`, `Icon` and `Spacer` are the leaves.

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

### Buttons and Focus

`new Button(label, onPress, { disabled })` makes a button. The player presses the button that has the focus with the `ui_accept` action, or clicks it. A click presses a button only when the press and the release of the left mouse button are both on that button. Phi calls `onPress` in the next update step, before `onUpdate()`, and only on the button that the player pressed. A disabled button cannot take the focus and cannot be pressed. `label`, `disabled`, `background` and `onPress` can change at any time.

`phi_ui` adds these actions to the input map when the game does not bind them in `phi.toml`:

| Action | Keyboard | Gamepad |
| :--- | :--- | :--- |
| `ui_up`, `ui_down`, `ui_left`, `ui_right` | Arrow keys | D-pad and left stick |
| `ui_accept` | Enter, Space | South (A) |
| `ui_back` | Escape | East (B) |
| `pause` | Escape | Start |

- The direction actions move the focus to the nearest control in that direction. At the last control, the focus stays. The first press of a direction gives the focus to the first control. On a focused slider or choice, left and right change the value and do not move the focus.
- A held key or a held stick moves the focus again after 0.4 s, and then each 0.12 s.
- A tap that goes down and up inside one frame is not lost. In `onUpdate()`, the action is pressed and `Input.actionJustPressed()` is true in that frame, and `Input.actionJustReleased()` is true in the next frame. `onFixedUpdate()` sees the press and the release in two fixed steps (see [Input in Each Phase](#input-in-each-phase)). Thus a quick tap moves the focus and presses a button. In a browser, a gamepad tap must last until the next frame, because the browser reads the gamepads once in each frame.
- Tab and Shift+Tab are never UI keys. In a browser they move the focus out of the canvas, so the canvas is not a keyboard trap. The desktop uses the same keys.
- When the mouse moves over a control, that control gets the focus. A mouse that does not move does not change the focus.
- While a modal layer is visible, only the controls of the top modal layer can take the focus, and the first one gets it. The scripts do not see the game actions and axes. An action that the player holds while the modal layer is visible stays hidden until the player releases it, so the press that selects Resume does not also act in the game. The UI actions and `pause` stay visible.
- The focused control has a ring with a width of 3 units and a gap of 3 units, in `#F2C46B`. The shape shows the focus, so the player does not need to see its colour.
- An action can use a direction of a stick in `phi.toml`, as in `{ device = "gamepad_stick", code = "LeftStickUp" }`.
- `Input.lastDevice` is `keyboard`, `mouse` or `gamepad`. It is the device of the last press or move of the player. It is `keyboard` before any input. Use it to show the control help of that device.

### Toggles, Sliders and Choices

```ts
import { Component } from "phi-engine/scene";
import { Button, Choice, Column, Layer, Settings, Slider, Toggle } from "phi-engine/ui";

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

`Settings.textScale` is the text size that the player selects, from 1 to 2. All text in the interface grows by this scale, and the layout makes the elements larger for it. A setter with a value outside 1 to 2 gives an error. Rust keeps the scale in `UiViewport`, so it stays when the scripts reload or the scene changes. After a script sets it, `Settings.textScale` gives the new value at once, and `this.ui.viewport.textScale` gives it from the next step.

### Interface Commands

| Direction | Message | Content |
| :--- | :--- | :--- |
| Script to Rust | `ui_create` | `id`, `parent` (null for a layer), `owner`, `kind` and all the `props` of the kind |
| Script to Rust | `ui_update` | `id` and only the `props` that changed |
| Script to Rust | `ui_remove` | `id`. Rust also removes the children |
| Rust to script | `viewport` in the step data | `width` and `height` in UI units, `scale` and `text_scale` |
| Rust to script | `ui_events` in the step data of the update phase | A list of `{ id, kind: "press" }` and `{ id, kind: "change", value }`. The value is a boolean for a toggle, a number for a slider and an option index for a choice |
| Script to Rust | `set_text_scale` | `scale`, from 1 to 2 |
| Script to Rust | `set_paused` | `paused`, true or false |
| Rust to script | `paused` and `pause_reason` in the step data | True while the game is paused, and `"game"`, `"focus"` or null |
| Script to Rust | `quit` | Nothing. Rust ignores it where the host cannot close the game |
| Rust to script | `can_quit` in the step data | True where `Game.quit()` closes the game |
| Script to Rust | `change_scene` | `path`, a path in the project |
| Rust to script | The `end_scene` phase | The first step of the frame after a frame with a `change_scene` command. The scripts destroy all entities and run no other hook |
| Rust to script | `last_device` in the input snapshot | `keyboard`, `mouse` or `gamepad` |

The scripts give positive element IDs from a counter. They are separate from entity IDs. The owner is a number for each component interface. The `props` names are the snake_case names of the properties, such as `corner_radius`. A colour is `[r, g, b, a]`, an offset is `[x, y]` and the options of a choice are a list of strings.

Rust checks each interface command. A wrong kind, a property that does not exist, a missing property, a wrong value, a slider with a wrong range or value, a choice with no options or a wrong selection, an unknown parent, a parent of another owner, the limit of 4,096 elements and a text scale outside 1 to 2 each give an error. Rust puts the error in the script error and in the log. The other commands of the step still apply.

## Desktop vs. WebAssembly Execution

- **Desktop**: `phi_script` bundles `scripts/index.ts` and the `phi-engine` modules via `bun build --target=browser --format=cjs` into an embedded QuickJS host (`rquickjs`), watching the `scripts/` directory for automatic hot-reload. `--format=cjs` needs Bun 1.1.30 or later. Before the first bundle, `phi_script` runs `bun --version` one time. A game with a TypeScript entry file does not start when Bun is missing or too old, and the error gives the install command or `bun upgrade`. `phi build --web` checks Bun with the same function, so both commands give the same message.
- **WebAssembly**: the page loads the same bundle with a `<script>` tag, after a small script that sets the CommonJS globals `module` and `exports`. The browser script host (`browser_host.rs`) calls `globalThis.__phiStep` with the same JSON as the desktop, in the same update order. Rust evaluates no code from text, so the page does not need `unsafe-eval`. The scripts load once and do not reload. A JavaScript exception becomes a script error with its message, and the game stops.

### The Same Game on Both Targets

A replay gives the same input to the desktop and to a browser. Then it compares the states. CI does this with Lampwarden (`tests/web/replay.spec.ts`). Each of its 134,693 values is equal on both targets. These rules keep the two targets equal:

- **Fixed updates from the first update.** A replay gives the input of each fixed update (`ReplayInput::step_fixed`). It starts at the first update of the game. The frame time is different in each browser, so a replay never gives input for each frame.
- **No other steps.** `Time.elapsed` counts the time of all the steps. If a page frame steps the game outside the replay, each value that reads `Time.elapsed` changes. An example is the height of a Gloom (`Math.sin(Time.elapsed * 3 + home.x)`). Thus a test page starts the game with `startStepped`, and the frames of the page do not step it.
- **Math functions can give a different last bit.** QuickJS uses the C library (glibc on Linux) for `Math.sin`, `Math.exp`, `Math.atan2` and `Math.hypot`. V8 uses its own functions. In 100,000 calls, V8 and glibc gave a different last bit in 36% of the `Math.hypot` calls and in 3% of the `Math.sin` calls. Such a difference is about 1e-16 of the value. Rust keeps the values of the scripts as 32-bit numbers, with about 1e-7 of precision. Thus these differences did not change a value in the Lampwarden replay. A game can still get a different result if it adds a very small difference many times. It can also get one if it compares two numbers that are almost equal. `+`, `-`, `*`, `/` and `Math.sqrt` give the same result on both targets.

Each target compiles one script host, so `phi_script` has no host trait. `ScriptSource` names where the scripts come from: `Watched(path)` on the desktop, with hot-reload, and `Page` on the web.

## How Data Moves Between Rust and the Scripts

1. Rust sends the full, current data of each new entity in each step until a step has no error. Rust then knows that the scripts accepted the entity. After that, Rust sends only the entity ID in each step, except for the dynamic body poses.
2. The scripts add a new entity once and keep that copy. If a later error makes the step fail, Rust sends the entity again, but the scripts ignore the new data. If an error occurs while the scripts add an entity, they try to add it again in the next step.
3. The scripts use the IDs only to find the entities that Rust added and that are now gone. If another tool removes an entity that a script added, the scripts still keep it.
4. A 3D rotation moves as the four numbers `[x, y, z, w]` of a quaternion, with no conversion. The scripts send only normalized rotations, because `transform3d.rotation` refuses a wrong value at the set (see "3D Rotations"). Rust normalizes a changed rotation as a guard. It keeps an unchanged quaternion exactly as it was. If a rotation has no length, or if a number is too large for a 32-bit number, Rust gives a command error. The entity then keeps its old rotation, and its other values still change.
5. The scripts send an entity back only when one of its values changed. `sdk/runtime/EntityValues.ts` finds these changes. There is one exception. When a script adds an entity, the scripts send its full data in the spawn command, and then again in the next update.
6. If a step fails, the scripts send the current values of the entities that they sent in that step. They also send its interface commands again. They do not repeat its other commands, such as spawn, camera, post-process, pause and sound commands. A destroy command repeats until Rust removes the entity. Its script identity remains dead and can be returned by a query until that removal.

### Script Protocol Version

When the script bundle loads, the runtime in the package sets the global `__phiProtocolVersion` to its script protocol version. Rust reads this global after the bundle loads. It reads it before the first step, because a runtime of another protocol can fail on the step data. Such a runtime can also send commands that Rust cannot read.

If the versions are different, or if the package sets no version, Rust stops the scripts. A reload with another version also stops the scripts of the old bundle. After a failed load, Rust waits for a script change before it loads the scripts again. The error gives both versions. It tells the developer to run `yarn add phi-engine@<engine version>` or to update phi. Then the developer starts the game again.

In a browser, the page loads the bundle before `start`. The browser script host reads the same global before the first step. A different version gives the `script` error kind, and the game stops.

Change `SCRIPT_PROTOCOL_VERSION` in `crates/phi_script/src/protocol.rs` and `PROTOCOL_VERSION` in `sdk/runtime/protocol.ts` together. Change them when one side can no longer read the data of the other side.

### Physics Data

Import physics data classes from `phi-engine/physics`. Use `entity.get(Body)` or `this.get(Collider3D)` to read the data of an entity. The calls give `null` if the data is absent. The character class matches the dimension of its collider.

```typescript
import { Vector3 } from "phi-engine/math";
import { Body, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class Crate extends Component {
  override onStart(): void {
    if (this.get(Body)?.kind === "dynamic") {
      Physics.applyImpulse(this.entity, new Vector3(0, 2, 0));
    }
  }
}
```

Use `body`, `collider2d`, `collider3d` and `characterBody` in an entity blueprint. A character needs a collider and cannot have a body. The shape has a `kind` field, for example `{ kind: "sphere", radius: 0.5 }`. Shape sizes and offsets use engine units. An impulse needs a dynamic 3D body and applies on the next fixed step. It is cancelled if the entity is removed, the body is no longer dynamic or its parent transform becomes singular. An impulse under a singular parent is rejected. It does not repeat after a failed script step. Physics validates numeric settings and shapes at the call. Shape and offset values are read-only. To change an offset, clone the vector, change the clone and set the offset to it. To change a shape, make a new shape and set the collider shape to it. An impulse is also cancelled if its target is removed or becomes static during the same script phase.

A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain. All its parts move with that body, but a ray gives the entity of the collider part that it hits. A character uses its own collider for `moveAndSlide()`. Other attached parts still take part in Rapier collisions.

Physics sends changed dynamic 3D poses and velocities before each script phase, as well as the local poses of character bodies under parents. In `onFixedUpdate()`, the transform has the result of the last fixed step. In `onUpdate()`, it has the latest result. `Body.linearVelocity` and `Body.angularVelocity` give copies of the latest 3D velocities. The runtime accepts the pose as shared data, so a colour change does not move a body. This also applies to the initial quaternion of a new entity. If Rust rejects a physics spawn, its next step tells the runtime to remove the script copy.


### Character movement

Use a 3D character body with a collider and no separate body. The safe margin must be positive. The maximum floor angle is from 0 to Math.PI / 2. Set its world-space `velocity` and call `moveAndSlide()` in `onFixedUpdate()`. The script adds gravity. A parent does not move the character. Rust converts the world movement result to its local transform.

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

The call moves the current script position, including a teleport earlier in the step. It removes the part of the velocity into a surface. The entity position and velocity change before the call returns.

`isOnFloor()`, `isOnWall()` and `isOnCeiling()` give the result of the last call. `getFloorNormal()` and `getWallNormal()` give the surface normals, or a zero vector. Use `getSlideCollisionCount()` and `getSlideCollision(index)` to read the hits. Each hit has the entity, point and normal. A bad index gives `null`.

A new character joins physics at the next sync. Calls in a frame update or before the character joins physics give a script error.


### Ray Queries

`Physics.intersectRay(from, direction, maxDistance, options)` gives the first 3D hit or `null`. The hit has the entity, point, surface normal and distance. The direction does not need a length of one.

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

The optional `mask` selects layer names from `phi.toml`. Omit it to query all layers. An empty mask selects none. The optional `exclude` list leaves out entities. Set `includeSensors: true` to query sensors too. Sensors are off by default.

Queries work in all script phases. They see the physics state and scene edits from before the phase. A script spawn, move or removal in this phase appears in the next phase. A layer name that is not in the project, a zero direction or a non-finite value causes a script error.

### Changes from Other Tools

Scripts do not replace a change that another tool makes to an entity that no script changed. There are two limits after the scripts add an entity:

- Scripts do not see changes that other tools make to its data, except for poses that physics moves.
- The scripts compare new values with their own old values, not with the values in Rust. If a script sets its old value again, the scripts do not send it. For example, the scripts last had an x value of 0, and another tool changes it to 3. If a script sets x to 0, it stays at 3 in Rust.

If a script changes any value of the entity, the scripts send all its data. This replaces all the changes that other tools made to the same data.

### Add a Field That Scripts Can Change

1. Add the field to its engine component. Give a new engine data class a private type-only member. Include the class in `EngineData`, its module exports and `RuntimeEntity.get()`. Add its data to the runtime and Rust wire types. If a blueprint can set the field, make sure that `spawn()` copies it.
2. Add the field to `sdk/runtime/EntityValues.ts`.
3. Add it to `EntityChanger.ts` and to `fields()` in `entity_sync.rs`. Use the same order in both files. The test changes each field separately. It checks only the data from the scripts to Rust, so also test the data from Rust to the scripts.


## Spot Lights

A script can add a spot light to a scene. A spot light points along its local negative Z axis. The two cone half-angles are finite numbers in radians. The angles must satisfy 0 <= inner <= outer <= pi/2. A wrong angle throws a `RangeError` at the call. Its range is in world units. Intensity has the same units and distance falloff as a point light.

```ts
import { Color } from "phi-engine/math";
import { Component, SpotLight } from "phi-engine/scene";

export class Lamp extends Component {
  override onStart(): void {
    const entity = this.scene.spawn({
      transform3d: { y: 3, rotX: -Math.PI / 2 },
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

A component can also read and change `this.get(SpotLight)`. The `shadows` field defaults to false. Shadows arrive in a later card.

Use `get(Type)` on an entity or component to read its `Sprite2D`, `Mesh3D`, `PointLight` or `SpotLight`. The result has the specified type, or is `null` when the data is absent. Read and change transforms directly with `transform2d` and `transform3d`. Use `getComponent()` for script components.
