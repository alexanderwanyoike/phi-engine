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

1. Rust sends the full data of an entity only when the scripts do not know that entity. In each phase, it also sends the IDs of all the live entities, so that the scripts can find the removed ones.
2. The scripts send an entity back only when one of its values changed. `sdk/EntityValues.ts` finds these changes. If you add a field to the data that scripts can change, add it there and to `entity_sync.rs`, the test that changes each field separately.
3. If a step fails, the scripts send the changes from that step again.

Thus, scripts do not replace a change that another tool makes to an entity that no script changed. If a script also changes that entity, the scripts send all its data and replace the other change.
