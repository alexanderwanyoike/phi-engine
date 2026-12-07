# ADR 0011: Generated name types and button questions in fixed steps

- **Status**: Accepted
- **Date**: 2026-12-06

## Context

The Scripts that TypeScript checks feature makes TypeScript find a wrong action, axis, key, scene or prefab name before the game runs. Today each of these names is a `string`. A wrong action, axis or key name gives `false` or `0` with no error. A wrong scene path fails only when the game runs.

The input API has one method for each case (`action()`, `actionJustPressed()`, `actionJustReleased()`). A new case needs a new method. Also, `InputState` evaluates the buttons once in each frame, and each fixed step of the frame reads the same values. A frame with two fixed steps gives a press to both steps, and a frame with no fixed step gives it to none.

The SDK ships TypeScript sources. The `/** @internal */` tag thus hides no engine member, such as `attach()`, `sync()` or `markDestroyed()`, from game code.

The owner approved the PRD recommendations and decided the design on 2026-12-06. [The script API style guide](../API_STYLE.md) gives the rules that follow from this design.

## Decision

1. **A committed names file.** `phi` reads `phi.toml`, the scene files and the prefab files, and writes `phi-names.d.ts` at the project root. The file adds the names to the empty `GameNames` interface of `phi-engine/game` by module augmentation. Each kind of name is a union of string literals. The game repo commits the file, so its CI needs no `phi` binary. `phi types`, `phi run` and `phi new` write the file. `phi types --check` and `phi build --web` refuse a missing or stale file. Phi writes and checks the file only for TypeScript projects. The SDK and the engine hold no game names.
2. **An empty set without the file.** Each name type (`ActionName`, `AxisName`, `ScenePath`, `PrefabPath`) reads one key of `GameNames`. Without the file, the type is `never`, so each name is a type error. The JSDoc of each name type tells the developer to run `phi types`.
3. **Questions that carry their answer type.** `Input.action(name, question)` is the one call for actions, and `Input.key(key, question)` is the one call for keys. A question is a frozen value of `PressQuestion<A>`, for example `Press.IsDown` (a `boolean`) or `Press.HeldTime` (a `number`). The call is generic over `A`, so the return type follows the question with no cast. A new case is a new entry in `Press`, and `Input` does not change.

   Action queries use the question to choose the return type.

   ```ts
   if (grounded && Input.action('jump', Press.PressedWithin(0.12))) jump();
   const charge = Input.action('dash', Press.HeldTime);
   ```

4. **Button states in fixed steps, in Rust.** `InputState` keeps a second set of button states for the fixed steps, a step counter, and the step of the last press and release of each button. Each fixed step shows each change once, also a tap between two steps. A pause stops the count. The scripts only compare whole step numbers. Thus a replay gives the same answers on the desktop and in a browser.
5. **Two forms hide the engine internals.**
   - Game code never makes or extends services and entities. Each module exports an interface with only the game members. The class with the engine members is in `sdk/runtime/`, which the package does not export.
   - `Component` and the interface elements, which game code extends or makes, and `PressQuestion`, a value that carries engine data, keep their engine members under symbol keys from `sdk/runtime/internal.ts`. The package `exports` map has no path to that file.

## Alternatives

| Alternative | Why Phi did not take it |
| --- | --- |
| Plain `string` names when the file is missing, as TanStack Router does | Its generator is optional. In Phi, a missing file is a mistake, and a fallback turns off each name check with no error. |
| Generate the file only in CI or at build time, and do not commit it | The CI of a game repo, such as Lukos Path 2, would need the `phi` binary. A build that changes a tracked file also hides drift. |
| One method for each case (`actionJustPressed()`, `actionHeldFor()`) | Each new case adds a method to `Input`. A question value keeps one entry point (style guide rules 1 and 2). |
| A TypeScript `enum` for `Press` and `Key` | The TypeScript handbook advises a const object, and an enum cannot carry an answer function. |
| Frame button states in `onFixedUpdate` | A press can show in no step or in two steps. Unity's Input System documents the same problem. |
| Press times as seconds that the scripts add up from frame times | The frame time is different in each browser, so a time made from frame times is different in a replay. Rust records the step of each press, and the scripts compare whole numbers. |
| `@internal` with `stripInternal` and built declaration files | The TypeScript docs call `stripInternal` an internal option that does not check its result, and the SDK would need a build step. |

## Consequences

- A wrong name is a red error in the editor and in `yarn typecheck`. A project with no names file has an error at each name, and the message shows `never`.
- A game repo whose CI has no `phi` binary cannot find a stale file in CI. `phi run` corrects the file at the next start, and `phi build --web` refuses it.
- Each example gets its own `tsconfig.json`, so the names of one game cannot pass in another.
- The root ESLint config allows the empty `GameNames` interface in that one file, because module augmentation needs it.
- Time questions round to whole fixed steps. At 60 steps in each second, `PressedWithin(0.12)` is 7 steps (0.117 s). In `onUpdate`, time questions give the value of the last fixed step.
- A tap between two fixed steps lasts one fixed step. A press during a pause does not reach the fixed steps.
- The old input methods go away in the same change that adds `Input.action(name, question)`, and all callers move in that change. The script protocol version goes up once for this feature.

## Sources

- Cloudflare Wrangler, a committed `worker-configuration.d.ts` and `wrangler types --check`: https://developers.cloudflare.com/workers/languages/typescript/
- SvelteKit generated types: https://svelte.dev/docs/kit/types
- TypeScript module augmentation: https://www.typescriptlang.org/docs/handbook/declaration-merging.html#module-augmentation
- TanStack Router `Register`: https://tanstack.com/router/latest/docs/framework/react/guide/type-safety
- Vite `ImportMetaEnv`: https://vite.dev/guide/env-and-mode
- Unity Input System, missed or duplicate events in fixed steps: https://docs.unity3d.com/Packages/com.unity.inputsystem@1.12/manual/timing-missed-duplicate-events.html
- leafwing-input-manager `ActionState` (`just_pressed()`, `current_duration()`): https://docs.rs/leafwing-input-manager/latest/leafwing_input_manager/action_state/struct.ActionState.html
- Bevy `ButtonInput`: https://docs.rs/bevy/latest/bevy/input/struct.ButtonInput.html
- TypeScript handbook, objects compared with enums: https://www.typescriptlang.org/docs/handbook/enums.html#objects-vs-enums
- TypeScript `stripInternal`: https://www.typescriptlang.org/tsconfig/#stripInternal
- typescript-eslint `no-empty-object-type`: https://typescript-eslint.io/rules/no-empty-object-type/
