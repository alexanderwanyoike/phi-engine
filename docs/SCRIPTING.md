# TypeScript Component Scripting (`sdk/` & `phi_script`)

Phi Engine uses an **object-oriented Component model** similar to Unity (`MonoBehaviour`) and Godot node scripts. Games do not need a Rust crate: every game is a project folder containing `phi.toml`, `scenes/*.scene.json`, and TypeScript component classes under `scripts/`.

## Lifecycle Execution Order

| Stage | Frequency | Component Hook | Typical Responsibility |
| :--- | :--- | :--- | :--- |
| `Startup` / spawn | Once per component | `onStart()` | Initial state, spawning starting entities |
| `FixedUpdate` | Fixed 60 Hz (`dt = 1/60`) | `onFixedUpdate(dt)` | Movement, gravity, collisions, physics |
| `Update` | Every rendered frame | `onUpdate(dt)` | Camera smoothing, animations, hit-flash, HUD |
| Despawn | Once before removal | `onDestroy()` | Death bursts, dropping loot, cleanup |

## Writing a Component

Import classes and services from `sdk/index.ts`:

```ts
import { Audio, Camera, Component, Input, Vector3 } from "../../../sdk";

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

Register all component classes in `scripts/index.ts` via `registerComponents({ ... })`, then attach them to entities in `scenes/main.scene.json` with exported `props` or spawn them at runtime via `this.scene.spawn({ ..., components: [{ type: MyComponent, props: { ... } }] })`.

## Desktop vs. WebAssembly Execution

- **Desktop**: `phi_script` bundles `scripts/index.ts` and `sdk/` cleanly via `bun build --target=browser --format=cjs` into an embedded QuickJS host (`rquickjs`), watching the `scripts/` directory for automatic hot-reload.
- **WebAssembly**: The exact same TypeScript SDK runs directly inside the browser's native JS engine with zero embedded JS VM overhead.

## How Data Moves Between Rust and the Scripts

1. Rust sends the full, current data of each entity until the scripts accept it. After that, Rust sends only the entity ID in each phase.
2. The IDs show the scripts which of the entities that Rust added are gone. They do not show this for an entity that a script added. If another tool removes that entity, the scripts still keep it.
3. The scripts send an entity back only when one of its values changed. `sdk/EntityValues.ts` finds these changes.
4. If a step fails, the scripts send the entity values that they sent in that step again. They do not repeat its other commands, such as spawn, destroy, camera, HUD, post-process and sound commands.

### Changes from Other Tools

Scripts do not replace a change that another tool makes to an entity that no script changed. There are two limits after the scripts accept an entity:

- Scripts do not see changes that other tools make to its data.
- The scripts compare new values with their own old values, not with the values in Rust. If a script sets its old value again, the scripts do not send it. For example, the scripts last had an x value of 0, and another tool changes it to 3. If a script sets x to 0, it stays at 3 in Rust.

If a script changes any value of the entity, the scripts send all its data. This replaces all the changes that other tools made to the same data.

### Add a Field That Scripts Can Change

1. Add the field to the data types and `serializeEntity()` in `sdk/`, and to `bridge.rs`.
2. Add the field to `sdk/EntityValues.ts`.
3. Add it to `EntityChanger.ts` and to `fields()` in `entity_sync.rs`. Use the same order in both files. The test changes each field separately.
