# TypeScript Component Scripting (`sdk/` & `phi_script`)

Phi Engine uses an **object-oriented Component model** similar to Unity (`MonoBehaviour`) and Godot node scripts. Games do not need a Rust crate: every game is a project folder containing `phi.toml`, `scenes/*.scene.json`, and TypeScript component classes under `scripts/`.

## Lifecycle Execution Order

| Stage | Frequency | Component Hook | Typical Responsibility |
| :--- | :--- | :--- | :--- |
| `Startup` / spawn | Once per component | `onStart()` | Initial state, spawning starting entities |
| `FixedUpdate` | Fixed 60 Hz (`dt = 1/60`) | `onFixedUpdate(dt)` | Movement, gravity, collisions, physics |
| `Update` | Every rendered frame | `onUpdate(dt)` | Camera smoothing, animations, hit-flash, HUD |
| Despawn | Once before removal | `onDestroy()` | Death bursts, dropping loot, cleanup |

Each hook is optional. `Component` has no body for the hooks, so a class that extends `Component` directly must not call a hook on `super`.

## Writing a Component

Import classes and services from the `phi-engine` package. In this repository, `yarn install` at the root links it to `sdk/`:

```ts
import { Audio, Camera, Component, Input, Vector3 } from "phi-engine";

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

The SDK also exports service types such as `InputService` and `CameraService`. Use them as TypeScript types.

`getComponent()` and `scene.findAllWith()` also accept an abstract base class, typed as `ComponentClass`. They find the components that are instances of that class. For example, Neon Survivors finds each `Hittable`.

Register all component classes in `scripts/index.ts` via `registerComponents({ ... })`, then attach them to entities in `scenes/main.scene.json` with exported `props` or spawn them at runtime via `this.scene.spawn({ ..., components: [{ type: MyComponent, props: { ... } }] })`.

## Desktop vs. WebAssembly Execution

- **Desktop**: `phi_script` bundles `scripts/index.ts` and `sdk/` cleanly via `bun build --target=browser --format=cjs` into an embedded QuickJS host (`rquickjs`), watching the `scripts/` directory for automatic hot-reload.
- **WebAssembly**: the page loads the same bundle with a `<script>` tag, after a small script that sets the CommonJS globals `module` and `exports`. The browser script host (`browser_host.rs`) calls `globalThis.__phiStep` with the same JSON as the desktop, in the same update order. Rust evaluates no code from text, so the page does not need `unsafe-eval`. The scripts load once and do not reload. A JavaScript exception becomes a script error with its message, and the game stops.

Each target compiles one script host, so `phi_script` has no host trait. `ScriptSource` names where the scripts come from: `Watched(path)` on the desktop, with hot-reload, and `Page` on the web.

## How Data Moves Between Rust and the Scripts

1. Rust sends the full, current data of each new entity in each step until a step has no error. Rust then knows that the scripts accepted the entity. After that, Rust sends only the entity ID in each step.
2. The scripts add a new entity once and keep that copy. If a later error makes the step fail, Rust sends the entity again, but the scripts ignore the new data. If an error occurs while the scripts add an entity, they try to add it again in the next step.
3. The scripts use the IDs only to find the entities that Rust added and that are now gone. If another tool removes an entity that a script added, the scripts still keep it.
4. The scripts send an entity back only when one of its values changed. `sdk/EntityValues.ts` finds these changes. There is one exception. When a script adds an entity, the scripts send its full data in the spawn command, and then again in the next update.
5. If a step fails, the scripts send the current values of the entities that they sent in that step. They do not repeat its other commands, such as spawn, destroy, camera, HUD, post-process and sound commands.

### Changes from Other Tools

Scripts do not replace a change that another tool makes to an entity that no script changed. There are two limits after the scripts add an entity:

- Scripts do not see changes that other tools make to its data.
- The scripts compare new values with their own old values, not with the values in Rust. If a script sets its old value again, the scripts do not send it. For example, the scripts last had an x value of 0, and another tool changes it to 3. If a script sets x to 0, it stays at 3 in Rust.

If a script changes any value of the entity, the scripts send all its data. This replaces all the changes that other tools made to the same data.

### Add a Field That Scripts Can Change

1. Add the field to the data types, `addWorldEntity()` and `serializeEntity()` in `sdk/`, and to `bridge.rs`. If a blueprint can set the field, make sure that `spawn()` copies it.
2. Add the field to `sdk/EntityValues.ts`.
3. Add it to `EntityChanger.ts` and to `fields()` in `entity_sync.rs`. Use the same order in both files. The test changes each field separately. It checks only the data from the scripts to Rust, so also test the data from Rust to the scripts.
