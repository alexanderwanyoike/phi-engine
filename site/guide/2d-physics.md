---
title: Add 2D physics
---

# Add 2D physics

Physics moves the objects of a game and stops them when they touch. This page makes one small top-down game in steps. A player walks in a room, pushes a crate, takes a coin and meets a ghost.

![The room of the guide project: the player, a crate, a coin and a ghost](/guide/2d-physics-room.webp)

The code on this page is the code of the project in `tests/guides/2d-physics`. CI plays each step of the page on the desktop. To play it, run `phi run tests/guides/2d-physics` in a copy of the Phi repository.

## Before you start

Make a project from the 2D template:

```sh
phi new my-game --template 2d
cd my-game
yarn install
phi run .
```

The template player already stops at the four walls of the room. The guide project keeps this player and these walls. It puts each object in a prefab file in `prefabs/`, so that this page can show each object in one file. It does not have the grid lines, the walk animation and the sound of the template, so that it shows only physics. You can keep them in your project.

## A wall and a player

Three words come first:

- A **collider** gives an entity a shape that physics can touch.
- A **body** tells physics how the entity moves. A `static` body does not move. A `dynamic` body moves when gravity, an impulse or another body pushes it.
- A **character body** is a body that a script moves. It stops at the colliders in its path and slides along them.

A **layer** is a name for a group of colliders. The template `phi.toml` already has a `[physics]` table with the `gravity_2d` line. Add the `layers` line with the layer names of the game. [Layers and masks](#layers-and-masks) tells how the layers select the colliders that touch.

<<< ../../tests/guides/2d-physics/phi.toml#physics{toml}

Then run `phi types`, so that TypeScript knows the layer names. A wrong layer name in a script is then a TypeScript error.

A wall has a static body and a rectangle collider. A collider without `layers` is on the first layer of the list, so the walls are on `world`:

<<< ../../tests/guides/2d-physics/prefabs/wall.pfb{json}

The player has a character body and a rectangle collider. The `floating` motion mode is for a game that you see from above. It has no floor, and the character can move in all directions.

<<< ../../tests/guides/2d-physics/prefabs/player.pfb{json}

The `PlayerController` script starts with its imports and fields. The next parts use `pushReach`, `pushStrength`, `coins` and `facing`:

<<< ../../tests/guides/2d-physics/scripts/PlayerController.ts#fields

In `onFixedUpdate()`, it sets the velocity of the character body and calls `moveAndSlide()`:

<<< ../../tests/guides/2d-physics/scripts/PlayerController.ts#move

- Call `moveAndSlide()` in `onFixedUpdate()`. Physics moves in fixed steps, so the character moves the same distance at each frame rate.
- `moveAndSlide()` moves the character by its velocity for one fixed step. When the character touches a collider, it stops at the collider and slides along it.
- In the floating mode, `moveAndSlide()` does not change `velocity` after a hit. This player sets its velocity again at each step, so this is not a problem. A script that keeps its speed from step to step must stop that speed itself. Read the hits with `getSlideCollisionCount()` and `getSlideCollision(index)`, and remove the part of the speed into the normal of each hit.
- `Input.vector()` gives a vector with a length of at most 1, so the player does not move faster on a diagonal.

In `onUpdate()`, the camera follows the position that the player has on the screen:

<<< ../../tests/guides/2d-physics/scripts/PlayerController.ts#camera

Physics moves the player only in the fixed steps. Between two steps, Phi shows a position between the last two positions, so the movement is smooth. `Physics2D.interpolatedPosition()` gives that shown position. `transform2d.position` changes only at a fixed step, so a camera that follows it moves in small jumps. As in the template, the camera moves half as far as the player, so the room stays in view.

The scene places the prefabs. A placement can change the name, the position and the scale of a prefab. This is the scene of the finished project, so it also places the crate, the coin and the ghost of the next parts. Until you make their prefabs, keep only the walls and the player:

<<< ../../tests/guides/2d-physics/scenes/main.scn{json}

## How a sprite and a collider fit

A sprite and a collider can have different sizes at the same scale. A collider that is larger than its sprite stops the player before the player touches the wall. A collider that is smaller lets the player go into the drawn wall.

| Sprite                 | Phi draws it from                       | The collider that fits it                          |
| ---------------------- | --------------------------------------- | -------------------------------------------------- |
| A sprite with an image | -1 to 1                                 | A rectangle with half extents of 1                 |
| A quad with no image   | `-shape_half_size` to `shape_half_size` | A rectangle with half extents of `shape_half_size` |
| A circle with no image | a radius of `shape_half_size`           | A circle with a radius of `shape_half_size`        |

- `shape_half_size` is 1 when the sprite does not give it. No sprite of this project gives it.
- The scale of the entity multiplies the sprite and the collider. The wall prefab has a scale of 0.4, so its drawn half size and its collider half size are both 0.4.
- A collider without a shape is a rectangle with half extents of 1. It fits a sprite with an image and a quad with the default `shape_half_size` of 1, so the walls and the crate use it.
- A quad with no image has round corners. Its rectangle collider has square corners.

Most art does not fill its image. The robot of the player is 13 of 16 pixels wide and 21 of 24 pixels high. It is half a pixel right of the centre of its image and half a pixel below the centre. So the player collider has:

- half extents of 13 / 16 = 0.8125 and 21 / 24 = 0.875
- an offset of 0.5 × 2 / 16 = 0.0625 to the right, and 0.5 × 2 / 24 = 0.041667 down

The `y` axis of the world goes up, and the rows of an image go down, so the offset is `[0.0625, -0.041667]`. To make the collider fit the art, use the debug view of [See the colliders](#see-the-colliders).

## A crate that you push

The crate has a dynamic body:

<<< ../../tests/guides/2d-physics/prefabs/crate.pfb{json}

- `linear_damping` slows the crate, so it stops again after a push. `angular_damping` does the same for its turn.
- The collider of the crate is on the `props` layer.

A top-down game has no gravity, because the floor is the ground that you see from above. The `gravity_2d = [0.0, 0.0]` line of the template sets this. Without gravity, the crate stays where it is until something pushes it.

## A ray

A ray is a line that starts at a point and finds the first collider in its direction. When the player presses Space, a ray goes from the player in the direction of the last move. If it finds the crate, an impulse pushes the crate.

The template has an action with the name `action` on Space and the South button of a gamepad, and its script plays a sound with it. The guide project gives this action the name `push`. Change the name in `phi.toml`, and remove the sound from the script:

<<< ../../tests/guides/2d-physics/phi.toml#push-action{toml}

A **mask** is the list of layers that a collider or a query can find. The push is in `onUpdate()`, because `Press.WasPressed` tells about the press of this frame:

<<< ../../tests/guides/2d-physics/scripts/PlayerController.ts#push

- `Physics2D.intersectRay()` gives the first hit, or `null`. A hit has the `entity`, the `point`, the surface `normal` and the `distance`.
- `mask: ['props']` lets the ray find only the colliders on the `props` layer, so the walls are not hits. An impulse on a static wall is a script error.
- `exclude` removes the player from the hits, because the ray starts in the collider of the player.
- `Physics2D.applyImpulse()` changes the velocity of a dynamic body at the next fixed step. A body with more mass gets a smaller change. The density of the collider and its area give the mass. With `hit.point` as the third value, the impulse acts at that point. A hit away from the centre of the crate also turns it.

`Physics2D.castShape()` moves a full shape in place of a line. `Physics2D.intersectShape()` finds all colliders in a shape. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#ray-queries) give all queries.

## A sensor for a pickup

A **sensor** is a collider that finds overlaps and does not stop other colliders. The coin has a sensor and no body, so physics does not move it.

<<< ../../tests/guides/2d-physics/prefabs/coin.pfb{json}

When the player goes into the coin, Phi calls `onTriggerEnter()` of the player script after the fixed step:

<<< ../../tests/guides/2d-physics/scripts/PlayerController.ts#pickup

- `onTriggerEnter()` gets the other entity. The `tag` of the coin tells the player what it touched.
- Phi calls `onTriggerExit()` when the overlap ends.
- After `destroy()`, Phi calls no more trigger hooks for the coin.

A crate that hits a wall gives no trigger events, because both are solid. Set `"contact_events": true` on the collider of the crate, and Phi calls `onContactEnter()` and `onContactExit()` of the scripts of both entities. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#contact-events) give the rules.

## Layers and masks

The layers of the project are in the `[physics]` table of `phi.toml`, as in [A wall and a player](#a-wall-and-a-player). The colliders use them so:

- A collider without `layers` is on the first layer of the list. So the walls are on `world`.
- A collider without a `mask` can touch all layers. An empty mask touches no layers.
- Two colliders touch only when the mask of each collider has a layer of the other.

The ghost floats to the player through the walls and the crate. Its mask has only the `player` layer:

<<< ../../tests/guides/2d-physics/prefabs/ghost.pfb{json}

<<< ../../tests/guides/2d-physics/scripts/Ghost.ts

- `getSlideCollisionCount()` gives the number of surfaces that the last `moveAndSlide()` touched. The ghost can touch only the player, so a touch sends the ghost back to its start.
- `Physics2D.resetPhysicsInterpolation()` tells Phi that the ghost jumped to a new position. Without it, the ghost slides back on the screen in one fixed step.

Add the `Ghost` component to `scripts/index.ts`, so that the ghost prefab can use it:

<<< ../../tests/guides/2d-physics/scripts/index.ts

| Collider | Layer    | Mask     | It touches                                   |
| -------- | -------- | -------- | -------------------------------------------- |
| Wall     | `world`  | all      | the player and the crate                     |
| Player   | `player` | all      | the walls, the crate, the coin and the ghost |
| Crate    | `props`  | all      | the walls and the player                     |
| Coin     | `pickup` | `player` | the player                                   |
| Ghost    | `ghost`  | `player` | the player                                   |

A query, such as the ray of the push, has its own `mask`. Without a mask, a query finds all layers.

## See the colliders

Add `debug_view = true` under `[physics]` in `phi.toml`. Phi then draws a line around each collider, over the sprites:

![A part of the guide project with the debug view: a line around the player, the crate, the coin and the ghost](/guide/2d-physics-debug.webp)

The colour of a line tells you what the collider does:

| Colour    | Collider                                                       |
| --------- | -------------------------------------------------------------- |
| Orange    | A static body, or a collider with no body on it or on a parent |
| Sky blue  | A dynamic body that is awake                                   |
| Grey blue | A dynamic body that sleeps                                     |
| Yellow    | A kinematic body                                               |
| Green     | A character body                                               |
| Pink      | A sensor, on all kinds of body                                 |

A dynamic body that stays still for a short time goes to sleep. Physics then does not move it until something wakes it, for example a touch or an impulse. So the resting crate has a grey blue line. A static, kinematic or character body keeps its colour when it stands still. Each line has a thin dark edge below it and to its right, so that you can also see the line on a light scene. The colours are the same on all three render levels.

A line shows the collider at the last fixed step of physics. The sprite of a moving body shows a position between the last two steps, so that it moves smoothly. So the line of a fast body can be a little in front of its sprite. This does not show a wrong collider.

Use the debug view to make a collider fit its sprite. An agent can turn on the debug view in a running game with the `physics_set_settings` tool and `{"debug_view": true}`, and then capture a frame. `phi.toml` does not change. The [agent tools](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/MCP_SPEC.md) give the details.

## A game from the side

Without the `gravity_2d` line, the gravity is `[0, -9.81]`, and the crate falls to the floor. CI tests the guide project with this gravity too.

A player in a game from the side needs the default motion mode in place of `floating`. Give it an empty `"character_body": {}`. In this mode, the character has a floor, walls and a ceiling. The script adds gravity to the velocity, and the player can jump only when `isOnFloor()` is true:

<<< ../../tests/replay/platformer-2d/scripts/PlatformPlayer.ts#side-view

The `jump` action of that project uses Space.

A character in this mode also goes up low steps and slopes, and a moving platform carries it. The [2D platformer test project](https://github.com/alexanderwanyoike/phi-engine/tree/main/tests/replay/platformer-2d) has a floor, platforms and coins. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#character-movement) give the floor angle, the step height and the other settings of a character.

## Next steps

- Read [Physics Data](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#physics-data) for all fields of bodies and colliders.
- Read [Collision Layers](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#collision-layers) for more about layers.
- Look at `examples/neon_survivors`. Its player finds crystals and enemies with `Physics2D.intersectShape()`, and its shots, enemies and pickups use five layers.
