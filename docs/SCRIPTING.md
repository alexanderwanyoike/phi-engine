# TypeScript Scripting Architecture (`phi_script`)

## Why TypeScript?

1. **Fast Iteration**: Edit `game.ts`, save, and the running game hot-reloads logic in milliseconds — no Rust recompile wait.
2. **Human & Agent Friendly**: TypeScript is clean, strongly typed, and the strongest language for LLM-assisted game creation.
3. **Zero-Overhead WASM Strategy**:
   * **Desktop (Win / Mac / Linux)**: Phi Engine embeds **QuickJS** (`rquickjs` — ~1 MB footprint, ES2023 support) directly inside the Rust binary. TypeScript is transpiled to plain JS on load/reload.
   * **WebAssembly (Browser)**: Instead of shipping QuickJS inside WASM, `phi_script` binds directly to the **browser's native JS engine** via `wasm-bindgen`.

## Boundary Design (Keeping 60+ FPS on Potatoes)

Crossing between Rust and JS thousands of times per frame is slow if done poorly. Phi Engine keeps the boundary coarse and clean:

* **Rust Plugins Own**: Rendering, bloom, audio mixing, physics/collisions, input polling, networking, and particle simulation.
* **TypeScript Owns**: Game rules, wave spawning, weapon behavior, scoring, state machines, AI decisions, and tuning values.

## Gameplay Script Contract (`game.ts`)

A game script exports lifecycle hooks that `phi_script` invokes each frame, passing a typed `PhiContext` object:

```ts
export interface PhiContext {
  dt: number;
  time: number;
  frame: number;
  input: {
    moveX: number;
    moveY: number;
    fire: boolean;
    dash: boolean;
    aimX: number;
    aimY: number;
  };
  spawn(def: SpawnRequest): number;
  despawn(id: number): void;
  setTransform(id: number, x: number, y: number, rotation?: number, scaleX?: number, scaleY?: number): void;
  setColor(id: number, r: number, g: number, b: number, a?: number, emissive?: number): void;
  playSound(sound: "shoot" | "hit" | "explosion" | "pickup" | "dash"): void;
  log(message: string): void;
}

export function onInit(ctx: PhiContext): void { /* ... */ }
export function onUpdate(ctx: PhiContext): void { /* ... */ }
```

## Hot Reload

On desktop, `ScriptPlugin` tracks the modification timestamp of the game's `.ts` / `.js` entry file. When a human or an AI agent edits `scripts/game.ts`, Phi Engine automatically transpiles (using `bun` if available, or its built-in lightweight TypeScript type stripper) and swaps the script module cleanly on the next `PreUpdate` tick — preserving or resetting state depending on the reload mode.
