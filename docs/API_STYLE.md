# Script API style guide

These rules apply to each public name in `sdk/` and to each script example in the docs. Each later PRD and HLDD follows them, and each review checks them. Each rule has a good example and a bad example. Some examples use names that the cards of the "Scripts that TypeScript checks" feature add, such as `Press` and `phi-names.d.ts`.

The current SDK, examples and templates do not follow all the rules yet. The cards of that feature move them. Each new or changed public name follows the rules now.

## 1. Use one entry point with typed values.

One call takes a value that tells what to do. Do not add one method for each case.
- Good: `Input.action('jump', Press.WasPressed)`
- Bad: `Input.actionJustPressed('jump')`

## 2. Add a value for a new case, not a method.

A new case is a new entry in the value set.
- Good: add `Press.HeldFor(seconds)` to `Press`.
- Bad: add `Input.actionHeldFor(name, seconds)` to `Input`.

## 3. Check the names that the game defines.

A name from `phi.toml`, a scene file, a prefab file or another project file has a name type from `phi-names.d.ts`.
- Good: `change(path: ScenePath): void`
- Bad: `change(path: string): void`

## 4. Keep run-time names as strings.

Names that scripts make while the game runs (entity names, tags) are `string`.
- Good: `findByName(name: string): Entity | null`
- Bad: a generated type for entity names.

## 5. Keep game content out of the engine.

The SDK gives mechanisms. The game gives colours, sounds, names and other content.
- Good: `const NeonCyan = new Color(0.06, 0.94, 1, 1);` in `palette.ts` of the game.
- Bad: `Color.NEON_CYAN` in the SDK.

## 6. Read engine data with `get(Type)`.

Do not add a shortcut for each data type. `transform2d`, `transform3d` and `visible` stay direct, because each entity has them.
- Good: `this.get(Mesh3D)`
- Bad: `this.mesh3d`

## 7. Use a plain const object or a string union for a closed set. Never use a TypeScript `enum`.

Use a frozen const object when a value carries a type or takes a parameter, or when the set is long. Use a string union for a short list of options.
- Good: `Press.IsDown`, `Key.Space`, `anchor: 'top-left'`
- Bad: `enum Key { Space }`

## 8. Make the return type follow the input.

Use a generic or a typed value. Do not return a union that the caller must narrow. Game code needs no cast and no `any`.
- Good: `action<A extends boolean | number>(name: ActionName, question: PressQuestion<A>): A`
- Bad: `action(name: string, question: string): boolean | number`

## 9. Use short, plain names.

Use the words of a game maker. Do not join many words into one name. Do not use graphics jargon in a script API name.
- Good: `Input.mousePosition()`
- Bad: `Input.mouseNdc()`, `actionJustPressed`

## 10. Write named values in PascalCase, and freeze them.

A named value cannot change.
- Good: `Vector3.Up`, `Press.IsDown`, `Color.White` (frozen)
- Bad: `Vector3.UP`, where `Vector3.UP.y = 2` changes it for each script.

## 11. Show game code only the game API.

A service or an entity is an interface with only game members. A class that games make or extend keeps its engine members under symbol keys from `sdk/runtime/internal.ts`.
- Good: `export const Input: InputService = runtimeInput;`
- Bad: `/** @internal */ sync(snapshot: InputSnapshotWire): void` on the exported class.

## 12. Give one way to do one thing.
- Good: `this.entity.destroy()`
- Bad: also `this.destroySelf()` and `this.scene.destroy(entity)`.

## 13. Make state that a script must not set read-only.
- Good: `get elapsed(): number`
- Bad: `public elapsed = 0` on `Time`.

## 14. Use a getter for a stored value and a method for a value that the call makes.

A method also takes arguments.
- Good: `Input.lastDevice`, `Input.mouseDelta()`
- Bad: `Input.getLastDevice()`, `Input.mouseDelta` as a getter that makes a new `Vector2`.

## 15. Use seconds, radians and engine units.

Put a unit in a name only when it is not the default.
- Good: `Press.HeldFor(0.5)` (seconds), `fovDegrees`
- Bad: `Press.HeldForMs(500)`, `fov` in degrees.

## 16. Refuse a wrong value at once.

When the types cannot find a wrong value, throw an `Error` or `RangeError` at the call. The message names the call, gives the value and shows a correct example.
- Good: `Press.HeldFor needs a time of 0 seconds or more, such as 0.5. It got -1.`
- Bad: `HeldFor(-1)` that is always false with no error.

## 17. Import from a module, never from the package root.
- Good: `import { Input, Press } from 'phi-engine/input';`
- Bad: `import { Input } from 'phi-engine';`

## 18. Follow the file names of the repo.

The SDK uses PascalCase files with one class or one type in each file. A game repo uses kebab-case files and imports with the `@/` alias.
- Good: `sdk/input/PressQuestion.ts`; `scripts/player/player-controller.ts` with `import { Jump } from '@/player/jump';`
- Bad: `sdk/input/press-question.ts`; `scripts/PlayerController.ts` with `import { Jump } from '../player/Jump';`

## 19. Use the same name for the same idea in 2D and 3D.

Add `2d`, `3d` or `2D` only where the data is different.
- Good: `transform2d` and `transform3d`; `Physics` and `Physics2D` with the same query names.
- Bad: `Physics.raycast()` and `Physics2D.castRay()`.

## 20. Show each design as real script code.

Each PRD and HLDD that adds script API shows a component that uses it.
- Good: a code block with a component class, its imports and its calls.
- Bad: only a list of signatures.

## 21. Mark an old name as deprecated for one minor release, then remove it.

An old name gets a `@deprecated` note that gives the new way. The next minor release removes it.
- Good: ``@deprecated Use `Body3D`. The next minor release removes this name.`` on `Body`. The game colours of `Color`, such as `NEON_CYAN`, had the same form with their own new way.
- Bad: an old name that stays with no note, or that goes away in the release that adds the new name.
