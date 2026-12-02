# TypeScript Component Scripting (`sdk/` & `phi_script`)

Phi Engine uses an **object-oriented Component model** similar to Unity (`MonoBehaviour`) and Godot node scripts. Games do not need a Rust crate: every game is a project folder containing `phi.toml`, `scenes/*.scene.json`, and TypeScript component classes under `scripts/`.

## Lifecycle Execution Order

| Stage | Frequency | Component Hook | Typical Responsibility |
| :--- | :--- | :--- | :--- |
| `Startup` / spawn | Once per component | `onStart()` | Initial state, spawning starting entities |
| `FixedUpdate` | Fixed 60 Hz (`dt = 1/60`), never while paused | `onFixedUpdate(dt)` | Movement, gravity, collisions, physics |
| `Update` | Every rendered frame. While paused, only on components with `runsWhenPaused` | `onUpdate(dt)` | Camera smoothing, animations, hit-flash, HUD, menus |
| Despawn | Once before removal | `onDestroy()` | Death bursts, dropping loot, cleanup |

Each hook is optional. `Component` has no body for the hooks, so a class that extends `Component` directly must not call a hook on `super`.

### Pause

`Game.pause()` and `Game.resume()` in `phi-engine/game` send a `set_paused` command. Rust applies it after the step, so `Game.paused` changes on the next step. If `onFixedUpdate()` pauses the game, the other fixed steps of that frame do not run. `Game.pauseReason` tells why the game is paused. It is `'game'` after `Game.pause()`, and `null` while the game runs.

The window host pauses the game with the reason `'focus'` when the window or the page loses the focus, or when the player cannot see it. It also releases all keys, mouse buttons and gamepad input, because the window gets no release after it loses the focus. When the window is visible and has the focus again, the host resumes the game. It resumes only its own pause. A game that `Game.pause()` paused stays paused. If a script calls `Game.pause()` during a focus pause, the reason becomes `'game'`, and the game stays paused when the focus comes back. `Game.resume()` ends a pause of each reason. A game that runs with `phi run --rpc` does not pause for focus, so `phi rpc step` and agents can run it while the window is in the background.

While the game is paused, Rust runs no `FixedUpdate` and the game time (`Time.elapsed`) does not increase. `Time.delta` still gives the frame time. `onStart()` and `onDestroy()` still run on all components. Only the components with `static runsWhenPaused = true` get `onUpdate()`, so a pause menu must set it, as this example shows.

```ts
import { Game } from "phi-engine/game";
import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class PauseMenu extends Component {
  static runsWhenPaused = true;

  override onUpdate(_dt: number): void {
    if (Input.actionJustPressed("pause")) {
      if (Game.paused) Game.resume();
      else Game.pause();
    }
  }
}
```

## Writing a Component

Import each name from its module of the `phi-engine` package. In this repository, `yarn install` at the root links the package to `sdk/`:

| Module | Exports |
| :--- | :--- |
| `phi-engine/scene` | `Component`, `Entity`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight` and their types, such as `EntityBlueprint` and `SceneAccessor` |
| `phi-engine/math` | `Vector2`, `Vector3`, `Color` |
| `phi-engine/game` | `Game`, `Time` and the type `PauseReason` |
| `phi-engine/input` | `Input` |
| `phi-engine/audio` | `Audio`, `SoundName` |
| `phi-engine/render` | `Camera`, `PostProcess`, and `Hud` until the interface elements replace it |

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

Each module also exports the type of its service, such as `InputService` and `CameraService`. Use them as TypeScript types.

`getComponent()` and `scene.findAllWith()` also accept an abstract base class, typed as `ComponentClass`. They find the components that are instances of that class. For example, Neon Survivors finds each `Hittable`.

Register all component classes in `scripts/index.ts` via `registerComponents({ ... })`, then attach them to entities in `scenes/main.scene.json` with exported `props` or spawn them at runtime via `this.scene.spawn({ ..., components: [{ type: MyComponent, props: { ... } }] })`.

## Desktop vs. WebAssembly Execution

- **Desktop**: `phi_script` bundles `scripts/index.ts` and the `phi-engine` modules via `bun build --target=browser --format=cjs` into an embedded QuickJS host (`rquickjs`), watching the `scripts/` directory for automatic hot-reload.
- **WebAssembly**: the page loads the same bundle with a `<script>` tag, after a small script that sets the CommonJS globals `module` and `exports`. The browser script host (`browser_host.rs`) calls `globalThis.__phiStep` with the same JSON as the desktop, in the same update order. Rust evaluates no code from text, so the page does not need `unsafe-eval`. The scripts load once and do not reload. A JavaScript exception becomes a script error with its message, and the game stops.

Each target compiles one script host, so `phi_script` has no host trait. `ScriptSource` names where the scripts come from: `Watched(path)` on the desktop, with hot-reload, and `Page` on the web.

## How Data Moves Between Rust and the Scripts

1. Rust sends the full, current data of each new entity in each step until a step has no error. Rust then knows that the scripts accepted the entity. After that, Rust sends only the entity ID in each step.
2. The scripts add a new entity once and keep that copy. If a later error makes the step fail, Rust sends the entity again, but the scripts ignore the new data. If an error occurs while the scripts add an entity, they try to add it again in the next step.
3. The scripts use the IDs only to find the entities that Rust added and that are now gone. If another tool removes an entity that a script added, the scripts still keep it.
4. The scripts send an entity back only when one of its values changed. `sdk/runtime/EntityValues.ts` finds these changes. There is one exception. When a script adds an entity, the scripts send its full data in the spawn command, and then again in the next update.
5. If a step fails, the scripts send the current values of the entities that they sent in that step. They do not repeat its other commands, such as spawn, destroy, camera, HUD, post-process, pause and sound commands.

### Script Protocol Version

When the script bundle loads, the runtime in the package sets the global `__phiProtocolVersion` to its script protocol version. Rust reads this global after the bundle loads. It reads it before the first step, because a runtime of another protocol can fail on the step data. Such a runtime can also send commands that Rust cannot read.

If the versions are different, or if the package sets no version, Rust stops the scripts. A reload with another version also stops the scripts of the old bundle. After a failed load, Rust waits for a script change before it loads the scripts again. The error gives both versions. It tells the developer to run `yarn add phi-engine@<engine version>` or to update phi. Then the developer starts the game again.

In a browser, the page loads the bundle before `start`. The browser script host reads the same global before the first step. A different version gives the `script` error kind, and the game stops.

Change `SCRIPT_PROTOCOL_VERSION` in `crates/phi_script/src/protocol.rs` and `PROTOCOL_VERSION` in `sdk/runtime/protocol.ts` together. Change them when one side can no longer read the data of the other side.

### Changes from Other Tools

Scripts do not replace a change that another tool makes to an entity that no script changed. There are two limits after the scripts add an entity:

- Scripts do not see changes that other tools make to its data.
- The scripts compare new values with their own old values, not with the values in Rust. If a script sets its old value again, the scripts do not send it. For example, the scripts last had an x value of 0, and another tool changes it to 3. If a script sets x to 0, it stays at 3 in Rust.

If a script changes any value of the entity, the scripts send all its data. This replaces all the changes that other tools made to the same data.

### Add a Field That Scripts Can Change

1. Add the field to the data types, `addWorldEntity()` and `serializeEntity()` in `sdk/runtime/PhiRuntime.ts`, and to `bridge.rs`. If a blueprint can set the field, make sure that `spawn()` copies it.
2. Add the field to `sdk/runtime/EntityValues.ts`.
3. Add it to `EntityChanger.ts` and to `fields()` in `entity_sync.rs`. Use the same order in both files. The test changes each field separately. It checks only the data from the scripts to Rust, so also test the data from Rust to the scripts.
