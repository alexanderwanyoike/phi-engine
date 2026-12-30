# Physics rigs, ragdolls and cloth

A physics rig puts bodies with joints on the bones of a 3D model, for hit boxes and ragdolls, and makes grids of bones a soft body, for cloth. The parts are kinematic hit boxes that follow the clip. A script, an agent or the CLI can start a limp or a powered ragdoll, and stop it with a blend back to the clip. A `joint` also holds two bodies together with no rig, for a door, a panel or a chain, in 2D and in 3D.

The website guide "Add ragdolls and joints" makes an enemy and a door in steps, from the project in `tests/guides/ragdolls`, which CI plays. The website guide "Add cloth" gives a character two tails, from the project in `tests/guides/cloth`. `tests/web/fixtures/ragdolls` has a limp fall, a powered hit, a start from a bone, a blend back and two drone panels, and CI checks that Chromium gives the same poses as the desktop.

This page is the reference for the files, the scripts and the tools. These pages tell more:

- [ARCHITECTURE.md](ARCHITECTURE.md#joints): how physics makes the joints, and the pairs of bodies that never touch.
- [ARCHITECTURE.md](ARCHITECTURE.md#physics-rigs): the components of the parts, the owner of each bone in each step, the drives of powered parts, the blend back and the reload of a saved rig.
- [SCRIPTING.md](SCRIPTING.md#joints): `Joint3D` and `Joint2D` in scripts, and their errors.
- [SCRIPTING.md](SCRIPTING.md#ragdolls): `PhysicsRig` in scripts, and its errors.
- [SCRIPTING.md](SCRIPTING.md#cloth): `ClothPiece` in scripts, and its errors.
- [ARCHITECTURE.md](ARCHITECTURE.md#the-cloth-list): the fields of a piece of cloth, and how physics runs it.
- [MCP_SPEC.md](MCP_SPEC.md): the `ragdoll_*` and `cloth_*` tools, `physics_set_joint` and the `phi rpc` commands.
- [ADR 0025](adr/0025-ragdolls-are-an-opt-in-plugin.md): why ragdolls are a plugin.
- [ADR 0026](adr/0026-cloth-is-an-opt-in-plugin-on-the-physics-world.md): why cloth is a plugin.

## Turn on the plugin

A rig with parts needs `ragdoll = true` in `[plugins]` of `phi.toml`, and a rig with a `cloth` list needs `cloth = true`. Without the plugin, the rig is a load error. A rig with only cloth needs no ragdoll plugin. Joints need no plugin.

```toml
[plugins]
ragdoll = true
cloth = true
```

## Joints

The `joint` field joins the body of its entity to the nearest body above it. The other body can be a `body` or a `character_body`. One of the two bodies must be dynamic.

```json
{
  "name": "Door",
  "transform3d": { "position": [0.5, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
  "body": { "kind": "dynamic" },
  "collider3d": { "shape": { "box": { "half_extents": [0.5, 1, 0.05] } } },
  "joint": { "kind": "hinge", "anchor": [-0.5, 0, 0], "axis": [0, 1, 0], "limits_degrees": [-100, 100] }
}
```

| Field | Kinds | Value |
| --- | --- | --- |
| `kind` | All | `fixed`, `hinge`, `ball` (only 3D) or `slider` |
| `enabled` | All | `false` for a broken joint. The default is `true`. |
| `anchor` | All | The joint point in the space of the entity: 3 numbers in 3D, 2 numbers in 2D. The default is the origin. |
| `axis` | 3D hinge, ball, slider | A direction in the space of the entity. A 3D hinge and a slider need it. A ball has `[0, 1, 0]` as the default. A 2D hinge has no axis. |
| `limits_degrees` | Hinge | The smaller and the larger angle, from -180 to 180 |
| `limits` | Slider | The smaller and the larger distance |
| `swing_degrees` | Ball | The largest angle between the two axes, from 1 to 180 |
| `twist_degrees` | Ball | The smaller and the larger angle around the axis, from -180 to 180 |
| `rest` | All | The pose with each angle and distance at 0. `scene.export` writes it. Do not write it by hand. |

- A joint without a limit moves freely. The pose of the entity when it loads or spawns has each angle and distance at 0.
- A new joint holds the two bodies where they are, and gives them no speed. A joint that is `enabled` again does the same.
- The two bodies of an enabled joint never touch each other.
- A body on a joint that a teleport moves goes with it. Call `Physics.resetPhysicsInterpolation()` on the moved body.

## The rig of a model

A model placement in a scene or a prefab can have a `physics_rig` field. The field needs scene and prefab version 24. A `cloth` list, or a rig with no `parts`, needs version 25.

```json
{
  "name": "Body",
  "model": "assets/models/characters/enemy.glb",
  "physics_rig": {
    "layers": ["enemy_parts"],
    "mask": ["world", "enemy_parts"],
    "parts": [
      { "bone": "Hips", "shape": { "capsule": { "radius": 0.16, "height": 0.44 } }, "mass": 14 },
      {
        "bone": "LeftArm",
        "shape": { "capsule": { "radius": 0.06, "height": 0.4 } },
        "offset": [0, 0.2, 0],
        "mass": 2.5,
        "joint": { "kind": "ball", "swing_degrees": 105, "twist_degrees": [-125, 15] }
      }
    ]
  }
}
```

| Field | Value | Default |
| --- | --- | --- |
| `layers` | The collision layers of the parts, one or more | Required |
| `mask` | The layers that the parts touch. It can be empty. | Required |
| `linear_damping` | 0 or more | 0.4 |
| `angular_damping` | 0 or more | 1.7 |
| `parts` | The list of parts. It can be empty. | An empty list from version 25. Required below it |
| `parts[].bone` | The name of a node of the model. The first node with that name in depth-first order. | Required |
| `parts[].shape` | A shape of `collider3d` | Required |
| `parts[].offset` | The centre of the shape in the space of the bone | `[0, 0, 0]` |
| `parts[].mass` | More than 0, in kilograms | Required |
| `parts[].joint` | A 3D `joint` with no `rest` and not broken. It joins the part to the nearest bone above it that has a part. | None |

The load, the spawn of a prefab and the agent tools check the field with the model. An error gives the path of the field and a name hint, such as `root.children[0].physics_rig.parts[3].bone: assets/models/characters/enemy.glb has no bone LeftArn. Did you mean LeftArm?`. Two parts on one bone, a joint on a part with no part above it, a mass of 0, no layers and an unknown layer are errors too. Each prefab has its own copy of its rig.

### Layers

- A part never touches the character body above its model, and a character does not see its own parts as a wall or a floor. You need no layer for this.
- Give the parts a layer of their own, and keep it out of the mask of each character. Then another character does not stand on a part.
- Put the layer of the parts in the `mask` of the rig, so that the limbs of a limp body touch each other. Two parts that overlap in the rest pose of the model never touch, so the hips and the thighs do not push each other away.
- A ray with the layer of the parts gives the entity of the bone.

### Cloth

A piece of cloth is a grid of bones of the model in the `cloth` list of the rig. Row 0 is at the collar, and `bones[row * columns + column]` is the bone of that row and column. The first `pinned_rows` rows follow the model, and the other rows are free. [The cloth list](ARCHITECTURE.md#the-cloth-list) gives each field and its default. In this rig, the tail touches the part on `Spine02`, and a second tail with the same `layers` and `mask` touches it:

```json
{
  "layers": ["parts"],
  "mask": ["world", "cloth"],
  "parts": [
    { "bone": "Spine02", "shape": { "capsule": { "radius": 0.13, "height": 0.4 } }, "mass": 8 },
    { "bone": "Head", "shape": { "sphere": { "radius": 0.135 } }, "mass": 4 }
  ],
  "cloth": [
    {
      "name": "tail_a",
      "bones": ["Tail_0_0", "Tail_0_1", "Tail_0_2", "Tail_1_0", "Tail_1_1", "Tail_1_2"],
      "columns": 3,
      "pinned_rows": 1,
      "layers": ["cloth"],
      "mask": ["parts", "cloth"]
    }
  ]
}
```

| Pair | Masks | Contact |
| --- | --- | --- |
| Tail and torso | The mask of the tail has `parts`, and the mask of the rig has `cloth` | Yes |
| Tail and tail | The mask of each tail has `cloth` | Yes |
| Part and part | The mask of the rig does not have `parts` | No |
| Tail and the character body of its model | Cloth never touches it | No, with all layers and masks |

The example shows two rows. A tail of a game character can have 31 rows of 3 bones.

For a character far from the camera, remove `cloth` from the mask of the tails. The tails then touch the torso and not each other, and the contact of the two tails is a large part of the cost of cloth. On a laptop with an Intel Core i5-11400H, a fixed step of a scene with one character and two tails of 93 bones each took 2.4 ms when the tails touched each other, 1.9 ms with the mask `["world", "parts"]` on the tails and 0.8 ms with no cloth (release build, with no window).

A still piece of cloth sleeps. At a very small model scale, a still piece can sleep in the air before it hangs, because the sleep speed of physics does not change with the scale.

### Cloth on parts

- The pinned rows of cloth below a limp or a powered part hold on to that part, so a collar stays on the neck in a fall and in a hit.
- Keep the free rows of cloth outside each part that the cloth touches. Free rows inside a light limp part push it around, and it does not come to rest. If a small part, such as a neck, has free rows inside it, make its shape smaller, or pin the rows that are inside it with a larger `pinned_rows`.

### See the cloth

Turn on the debug view (`debug_view = true` under `[physics]` in `phi.toml`, or `physics_set_settings` with `{"debug_view":true}`). It draws a line for each edge of the grid of each piece of cloth that runs, between its particles after the last step. The edges of the pinned rows are light yellow green, and the edges of the free rows are dark yellow green.

If a piece of cloth looks wrong, look at the pinned rows first. A wrong `columns` with the same number of bones, such as 31 in place of 3 for a piece of 93 bones with 1 pinned row, passes the checks. The light lines then go in a zigzag over the top third of the piece, and not only along its top row.

### Masses

- A part keeps its mass at each scale of the model.
- Keep each part at most 20 times as heavy as the lightest part that carries it. A heavy part on a light part makes a chain that shakes and stretches. The engine does not change a mass.
- A collider on a bone with no part, such as a helmet, adds its mass to the body of the nearest part above it.

### Limits and clips

- A clip can turn a bone past a limit, for example a walk that bends the spine. A limp part that starts outside a limit goes back to the limit in some steps.
- The drive of a powered part widens its limits to contain its clip pose in each step, so a limit never fights the clip.
- `ragdoll_get_state` gives the angles of each part, also for an animated part, and `outside_limits` for a part outside its limit.

## The first rig of a model

`phi rig make` writes the first rig onto the model node of a prefab:

```sh
phi rig make prefabs/enemies/enemy.pfb --bones Hips,Spine02,Head,LeftArm --layers enemy_parts --mask world,enemy_parts
```

- Each part is a capsule along +Y, around the middle of its bone. Its height is the length of the bone to its child that is farthest along +Y. A bone with no child along +Y is an error. Add its part by hand.
- The radius is the mean distance of the skin from the +Y axis of the bone. Each vertex belongs to the bone with its largest weight. The vertices of a bone with no part go to the nearest part above it, so give each arm and each leg its parts. If not, the torso gets their vertices and is too wide. A shin with no foot part gets the vertices of the foot and is also too wide. Add a foot part, or make the radius and the mass of the shin smaller by hand.
- A part that is wider than its bone is long, such as the hips, is a ball.
- A part with fewer than 8 vertices gets the radius of the nearest part above it, or of the first part below it. A radius is at least a tenth of the length of the bone. A model with no skin gets this tenth for each part.
- Each part with a part above it gets a ball. Its `swing_degrees` and `twist_degrees` contain the angles of all clips of the model, with 5 degrees more on each side. A model with no clips gets 45 degrees and -30 to 30 degrees.
- The command prints the range of the angles of each part around x, y and z. A part that turns around one axis only can be a hinge. The command never chooses a hinge, because a wrong hinge is worse than a ball.
- `--node Body` gives the model node of a prefab with more than one model. The command never writes over a rig that exists, and it does not change the version of an older prefab.
- The mass of each capsule is 1000 kg per cubic metre. A game character of 1.8 m with 28 bones and 11 parts gets 80 kg: hips 11.7 kg, spine 14.9 kg, head 4.9 kg, thighs 9 to 10 kg, shins 9 to 10 kg, upper arms 2.7 to 3.4 kg and forearms 2.4 kg. No part has more than 6 times the mass of a part that it is joined to.
- Check the size of a part by hand if its mesh is on one side of its bone, such as a head with a long snout. The capsule stays around the bone, so it is then too wide and too heavy. Parts on all bones of a short spine overlap, so their masses are too large in all. Give the spine one or two parts.

## Ragdolls in scripts

```ts
import { PhysicsRig } from 'phi-engine/physics';

const EnemyRig = PhysicsRig.of('assets/models/characters/enemy.glb');
// In a component of the enemy root:
const rig = this.entity.findChild('Body')?.get(EnemyRig);
rig?.startRagdoll({ strength: 0.6 });
```

| Call or value | Effect |
| --- | --- |
| `startRagdoll()` | The parts become a limp ragdoll at once. Each part keeps the speed that the clip gave it. |
| `startRagdoll({ strength })` | From 0 (limp, the default) to 1 (stiff). Above 0, the parts follow the clip with a spring, and the hips hold the model on its feet. |
| `startRagdoll({ from: 'Spine' })` | Only the part on that bone and the parts below it start. The other parts stay on the clip. |
| A second start | Adds the parts that have not started, and sets the strength on all started parts. A lethal hit after a hit is a start with no strength. |
| `stopRagdoll({ blend })` | The started parts blend back to the clip in `blend` seconds. The default is 0.2. |
| `ragdoll` | `'off'`, `'limp'`, `'powered'` or `'blending'`, at the start of the script phase |
| `settled` | `true` when the rig is limp or powered and each started part sleeps |

- The parts are `dynamic` in `Body3D.kind` at once, so `Physics.applyImpulse()` on a part in the same phase moves it.
- A powered part is a little behind its clip, and more at a low strength. In a walk at full strength, the head of a game character is about 4 degrees behind its clip, and about 9 degrees at a strength of 0.25. A powered hit reaction normally lasts less than a second, so this lag is acceptable. With the clip held still in a bent pose, the head stays within 1.2 degrees of its clip at full strength and 2.9 degrees at 0.25.
- A powered part holds the weight of the parts below it, so a bent pose does not sag. A part whose chain hangs below its joint in the rest pose, such as a leg or an arm of an A-pose, does not.
- A part on a moving lift never sleeps, so a game that removes dead bodies also needs a timer.
- The state of a ragdoll is not in `scene.export`. The model starts animated again.

### Rules for a game

- **Hold the clip after a death.** The clip still moves each bone that has no part, such as the fingers. Play the clip with `speed: 0` after a lethal hit.
- **Move the character in `onFixedUpdate()`.** A part gets the speed of the fixed steps of its character. A character that `onUpdate()` moves gives no walk speed to its parts, and the picture shows the bones at a wrong place until the next fixed step.
- **Stop before a teleport.** A started body stays where it is when the character teleports. Call `stopRagdoll({ blend: 0 })` first, then move the character and call `Physics.resetPhysicsInterpolation()` on it. A teleport in the same phase as a start puts the parts at the new place with no speed, in both orders.
- **Reset the character for a teleport of cloth.** Cloth below a body that teleports goes with it and keeps its shape, when `Physics.resetPhysicsInterpolation()` resets that body. A model with no body above it, such as a flag on a pole that a script moves, cannot teleport its cloth. Turn the piece off and on in the same phase, and it starts again from its rest shape at the new place.
- **Do not change a part.** A script, RPC or MCP cannot change the body, the collider or the joint of a part, or of a free bone of cloth. Change the `physics_rig` field of the model.

## Agents and saved files

- `ragdoll_start`, `ragdoll_stop` and `ragdoll_get_state` start, stop and read a ragdoll. `ragdoll_set_rig` gives a model a new rig, and `prefab_export_json` writes the rig of a prefab instance into its prefab file. `physics_set_joint` adds, changes or removes a joint. `phi rpc ragdoll <id>` prints the state.
- `cloth_set` turns a piece of cloth off and on, tunes it and resets it, and `cloth_get_state` reads the pieces. `phi rpc cloth <id>` prints the state.
- On the desktop, a saved prefab or a save of the current scene changes the rigs of the running game. A bad file keeps the last good rigs, and `ragdoll_get_state` and `cloth_get_state` give its error as `file_error`.
- A new rig stops the ragdoll of its model at once.
- A new rig, from a save or from `ragdoll_set_rig`, starts again each piece of cloth that it changes, with the new values and with no values of `set()` or `cloth_set`. The piece keeps `enabled`. A piece that the new rig does not change stays as it is. The free bones of a piece that the new rig changes or removes go back to the clip at once. A new `layers` or `mask` of the rig changes each piece that has no `layers` or `mask` of its own. A rig with only cloth needs no ragdoll plugin.
