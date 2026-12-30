---
title: Add ragdolls and joints
---

# Add ragdolls and joints

A physics rig puts bodies with joints on the bones of a 3D model. The parts are hit boxes that follow the clip. A script can make them a ragdoll: a limp body that falls, or a powered body that follows its clip with a spring and moves when something hits it. This page makes an enemy that walks, takes a hit, dies and comes back. Then it adds a door on a hinge in 3D and in 2D.

The code on this page is the code of the project in `tests/guides/ragdolls`. CI plays it on the desktop and checks each step. The project uses the block character of the engine tests, which the test writes to `assets/models/block.glb`. To play it in a copy of the Phi repository, run `cargo test -p phi_engine --test guide_ragdolls` one time, then `phi run tests/guides/ragdolls`.

## Turn on ragdolls

Ragdolls are a plugin. Turn it on in `phi.toml`, and give the parts a collision layer of their own:

<<< ../../tests/guides/ragdolls/phi.toml#ragdolls{toml}

The parts of a rig never touch the character body of their model, so you do not need a layer setup for that. Keep `enemy_parts` out of the mask of each character. Then another character walks through a part and does not stand on it.

## Make the first rig

`phi rig make` writes a `physics_rig` onto the model node of a prefab. Give the bones that get a part, the layers of the parts and the layers that the parts touch:

```sh
phi rig make prefabs/enemies/enemy.pfb --bones Hips,Spine02,Head,LeftArm --layers enemy_parts --mask world,enemy_parts
```

Each part is a capsule along its bone to its child bone. The skin around the bone gives its radius. Each part below another part gets a ball joint. The limits of each ball contain the angles of all clips of the model, with 5 degrees more on each side. The command prints the angles of each part, so you can see which part turns around one axis only. Such a part, for example a knee, can be a hinge. Change it by hand.

The command gives each capsule the mass of water. A game character of 1.8 m with 28 bones and 11 parts gets 80 kg, with these masses:

| Part           | Mass          |
| -------------- | ------------- |
| Hips           | 11.7 kg       |
| Spine          | 14.9 kg       |
| Head           | 4.9 kg        |
| Each thigh     | 9 to 10 kg    |
| Each shin      | 9 to 10 kg    |
| Each upper arm | 2.7 to 3.4 kg |
| Each forearm   | 2.4 kg        |

Give each arm and each leg its parts. The skin of a bone with no part goes to the nearest part above it, so a torso with no arm parts below it gets too wide. A shin with no foot part also gets too wide, as in this table. Add a foot part, or make the shin smaller by hand. A model with no skin gets thin parts with a radius of one tenth of the bone, and their masses are too small. Set these masses by hand.

If you change a mass, keep each part at most 20 times as heavy as the lightest part that carries it. A heavy part on a light part makes a chain that shakes and stretches.

The block character of this page has no child bones below its arms and legs, so the command cannot make its rig. This rig is written by hand. Each block has a box part, and the legs are hinges at the hips:

<<< ../../tests/guides/ragdolls/prefabs/enemy.pfb{json}

## Limits and the walk clip

A limit holds a limp part. A clip can turn a bone past a limit, for example a walk that bends the spine. A limp part that starts outside a limit goes back to the limit in some steps. The drive of a powered part widens its limits to its clip pose, so a limit never fights the clip.

`phi rig make` writes limits that contain the clips. For a limit that you write by hand, start the game with `phi run . --mcp` and call the MCP tool `ragdoll_get_state` with the ID of the model root. It gives the angles of each part, and `outside_limits` is `true` for a part that the clip turns past its limit.

## A hit and a death

Make a key for the rig and for the clips of the model, as for `Animator.of()`:

<<< ../../tests/guides/ragdolls/scripts/Enemy.ts#keys

A hit starts a powered ragdoll for a short time. A lethal hit starts a limp ragdoll:

<<< ../../tests/guides/ragdolls/scripts/Enemy.ts#hit

- `startRagdoll()` makes the parts free of the clip at once. A part keeps the speed that the clip gave it, so the enemy falls in the direction of its walk.
- `strength` goes from 0 (limp, the default) to 1 (stiff). A powered part follows its clip with a spring, and the hit bends it. The enemy stays on its feet. A powered part is a little behind its clip, and more at a low strength. In a walk at full strength, the head is about 4 degrees behind its clip, and about 9 degrees at a strength of 0.25. A short hit reaction does not show this.
- `stopRagdoll({ blend })` blends the parts back to the clip in `blend` seconds.
- After a death, the clip still moves each bone that has no part, such as the fingers of a real character. Play the clip with speed 0 to hold it.
- `rig.ragdoll` is `'off'`, `'limp'`, `'powered'` or `'blending'`. `rig.settled` is `true` when each part of a limp or powered rig sleeps. A part on a moving lift never sleeps, so a game that removes dead enemies also needs a timer.

## Hit the bone that the ray finds

A ray with the layer of the parts gives the entity of the bone. Push that bone at the hit point, so the part that the ray hits turns most:

<<< ../../tests/guides/ragdolls/scripts/Gun.ts#shoot

To make only the upper body limp, give a bone: `startRagdoll({ from: 'Spine' })` starts the part on `Spine` and the parts below it. The hips and the legs stay on the walk.

## Move the character in onFixedUpdate()

<<< ../../tests/guides/ragdolls/scripts/Enemy.ts#move

A part gets the speed of the fixed steps of its character. Move the character in `onFixedUpdate()`, as `moveAndSlide()` demands. A character that `onUpdate()` moves gives no walk speed to its parts, and the picture shows the bones at a wrong place until the next fixed step.

## Stop the ragdoll before a teleport

A limp body stays where it falls when the character moves. So stop the ragdoll with a blend of 0 before you teleport the character, and reset its interpolation:

<<< ../../tests/guides/ragdolls/scripts/Enemy.ts#respawn

The parts are then kinematic again, and they go with the character to the new place.

## A door on a hinge

A `joint` holds the body of an entity to the nearest body above it. You do not need a rig for it. This door turns around its left edge, up to 100 degrees to each side:

<<< ../../tests/guides/ragdolls/prefabs/door.pfb{json}

The anchor and the axis are in the space of the door. The pose of the door when it loads has the angle 0. The 2D door is the same, with a 2D body and collider. A 2D hinge has no axis:

<<< ../../tests/guides/ragdolls/prefabs/door-2d.pfb{json}

A script gets the joint with `get(Joint3D)` or `get(Joint2D)`. Set `enabled` to `false` to break it, and the door falls. A 3D joint can also be a `fixed` joint, a `ball` or a `slider`. A 2D joint can be `fixed`, a `hinge` or a `slider`.

## Next steps

- Read [Physics rigs and ragdolls](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/PHYSICS_RIGS.md) for each field of a rig and a joint, and for each rule.
- Read [Ragdolls](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#ragdolls) and [Joints](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#joints) in the scripting notes for the errors of each call.
- An agent can start, stop and read a ragdoll and change a rig with the MCP tools `ragdoll_start`, `ragdoll_stop`, `ragdoll_get_state` and `ragdoll_set_rig`, and change a joint with `physics_set_joint`.
