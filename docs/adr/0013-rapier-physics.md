# ADR 0013: Rapier is the physics engine of Phi

- **Status**: Accepted
- **Date**: 2026-12-06

## Context

The Physics and collisions feature gives Phi bodies, colliders, sensors, a character body, named layers, queries and collision events for 2D and 3D games. Today the examples use hand-written circle and box tests.

Phi needs a physics engine that:

- works in 2D and in 3D,
- builds from Rust with no C or C++ toolchain, also for WebAssembly,
- does not need a second ECS,
- gives the same results on the desktop and in a browser, because the replay test compares the two,
- has a character controller with move-and-slide, steps, ground snap and slope limits,
- has a permissive license.

The owner approved the four PRD recommendations on 2026-12-06:

- one crate with a 2D and a 3D plugin in every build,
- Rapier `enhanced-determinism` now,
- smooth positions between fixed steps,
- Godot names in the scripts.

## Decision

1. **Rapier for 2D and 3D.** Phi uses `rapier3d` and `rapier2d` (Apache-2.0) at exactly `=0.36.1`, released on 2026-10-10. Phi uses the `PhysicsWorld` type of Rapier 0.33 and later, and a copy of its `KinematicCharacterController` for the character body (point 6).
2. **Features.** `default-features = false`, with these features:

   | Feature | On | Reason |
   | --- | --- | --- |
   | `dim3` or `dim2`, `f32`, `std` | Yes | The defaults of each crate, written out because the default features are off |
   | `enhanced-determinism` | Yes | The same results on all platforms and in WebAssembly, if the bodies are added and removed in the same order. It also turns on `libm` and scalar math in Rapier's glam (`glamx`) |
   | `debug-render` | Yes | `DebugRenderPipeline` gives the collider lines of the debug view |
   | `simd8` | No | Rapier says that it is a separate determinism domain and cannot go with `enhanced-determinism` |
   | `parallel` | No | It adds rayon. Phi's scenes are small, and the web build has no threads |
   | `serde-serialize` | No | Snapshots are out of scope. Netcode can turn it on later |

   Rapier's glam is thus scalar on all targets. Phi's own glam uses scalar math too, by the decision on glam `scalar-math` in [ADR 0012](0012-entity-tree-and-prefabs.md). The world poses that physics reads thus have the same bits on the desktop and in a browser.

3. **One crate with two plugins.** `phi_physics` depends on `phi_core`, `phi_scene`, `rapier3d` and `rapier2d`. It has `Physics3DPlugin` and `Physics2DPlugin`. The 2D and 3D modules share their source files through a small `dim` module of type aliases, as bevy_rapier and Avian do. A file that both use compiles two times, and `lib.rs` allows this one clippy lint (`duplicate_mod`) for the crate. The script calls in `phi_script` and the query tools in `phi_rpc` do the same with one file each, and only their modules allow the lint. The component types (`Body`, `Collider3D`, `Collider2D`, `CharacterBody`) are plain data in `phi_scene`. Scene files, prefabs, `SceneCommand`, RPC and MCP thus use no Rapier type. `phi_script` and `phi_rpc` depend on `phi_physics`, and `phi_engine` re-exports it. The strict crate graph in `AGENTS.md` changes in this way. `phi_render` does not depend on `phi_physics`. `phi_core` gets only one new stage, `FixedPostUpdate`.
4. **Synchronous script calls.** A script calls `moveAndSlide()` and the queries (`intersectRay`, `castShape`, `intersectShape`) during its step, and Rust answers before the script goes on. `isOnFloor()` is thus correct on the next line, as in Godot. `phi_script` gives the scripts one function into Rust, a Rust function in QuickJS and a `wasm-bindgen` closure in the browser. `moveAndSlide()` works only in `onFixedUpdate`.

   Planned API (from the `PlayerController` example of the Physics and collisions HLDD):

   ```ts
   override onFixedUpdate(dt: number): void {
     const body = this.get(CharacterBody3D);
     if (!body) return;
     if (!body.isOnFloor()) body.velocity.y -= this.gravity * dt;
     body.moveAndSlide();
   }
   ```

5. **Phi's replay test is the proof of determinism.** A physics replay compares exact positions on the desktop and in Chromium. Physics adds bodies in entity index order and sorts the events of each step.
6. **A copy of the character controller.** The controller of `rapier2d` 0.36.1 calculates the angle of a surface with `Vec2::angle_to` in `compute_hit_info` and in `handle_stairs`. That angle has a sign, so a surface that faces to the right gives a negative angle. Then a wall to the left of the character is a floor: a character that walks to the left does not take a step, and a steep slope does not make it slide. The 3D controller uses `angle_between`, which has no sign, so 3D does not have this fault. The master branch of Rapier has the same code. Phi thus keeps a copy of the file in `crates/phi_physics/src/shared/character_controller.rs`, with the Apache-2.0 credit of Rapier. The two crates of Rapier have the same file, so 2D and 3D use the same copy. A correction in the copy then works in the two dimensions. The copy uses the angle with no sign at the two places. The angle and the horizontal tangent come from the `dim` modules. The copy also calculates in `climb_along_surface` if a move goes up or down along a surface. The calculation of Rapier gives a small float error on a flat floor, and the controller took it for a slip, so a character that walked stopped in some steps. The copy has eight more changes:
   - It casts with `cast_with_margin` in `crates/phi_physics/src/shared/margin_cast.rs`. The cast of parry with a target distance can miss a surface that is much larger than the character, and a box character that stood on a wide floor fell through it. The new cast finds the time at which the bare shapes touch, and moves it back along the normal by the margin, as the first form of `CharacterVirtual` in Jolt Physics did. Of a box, it uses only the part near the move (`near_part.rs`), because the precision of parry goes down with the size of the largest shape. If the center of the character is deeper in the box than half its size, the cast uses the full box, because a face of the cut can then be the nearest face. If the shapes touch at the start, the hit comes from the contact query of parry. The cast treats each surface as a plane. A corner or the end of a floor can thus come nearer than the margin, but it does not go into the character. If a character walks nearly parallel to a surface, a contact with the end of that surface can come before the character is there, by less than the size of the character. At an angle of less than 0.3 degrees, the cast finds the surface late, and in a test the gap went down to 0.0035 with a margin of 0.01. An approach of less than 1e-6 of the way is a move along the surface and not a hit, because the cast of parry to a large polygon gives a wrong time for it. The cast for the height of a step also goes on from the time of the hit to the place where the shapes touch, because the time of parry can be too early on a large polygon. If they do not touch, there is no hit, because parry can hit an edge that the shape passes.
   - The normal of a hit and of the floor is the exact normal of a flat face (`flat_face.rs`), if the normal of parry is less than 0.29 degrees from that face. Parry calculates the normal from two points across the gap, and the float error gave a tilt of up to 0.09 degrees. A cylinder that pushed a wall for 2,000 moves thus went 3.3 units along it. The faces are those of a box, a 2D rectangle and a 2D polygon, and the two ends of a cylinder. All other surfaces keep the normal of parry. A round obstacle has no flat face at its side. A character that walks exactly at its middle can thus stay there, or an error of the normal pushes it slowly to one side.
   - The ground comes from `ground_contacts.rs`. If the character touches a surface at a distance of about 0, the contact query of parry gives a normal with no meaning, and the character had no floor for one step. The normal then comes from a place 0.005 higher. The same occurs when the segment of a capsule or the center of a sphere is at the surface, because parry calculates the distance from there. Two boxes do not use the higher place, because their normal is correct at each distance.
   - A ceiling needs the same angle from straight down as in `move_and_slide`. In Rapier, a float error in the normal of a step makes a ceiling, and the character stops at the step.
   - Only a walk into a surface can be a step, as in Jolt Physics. In Rapier, a character that falls between a steep slope and a wall is lifted.
   - Each move pushes the character out of a collider first, as in Godot. Rapier does this only for a move of zero, and a character that moved came out by 0.1 mm for each hit. The push gives the full margin again, by at most a quarter of the height in one move, as in Rapier. It uses only the near part of a box, because the contact query of parry can give a depth that is not there on a large box. The push satisfies all the colliders that the character is in, so it goes up out of a V of two slopes. Between two colliders that push against each other, such as a floor and a ceiling, there is no push. The push is a cast that stops before each collider that the character is not in, so it does not go through a thin ceiling, and it then goes along that collider. The push does not turn off the ground snap of the move. A floating character uses the same push. A gap that is only smaller than the margin still grows by 0.1 mm for each hit.
   - It has no friction with kinematic bodies. In Rapier, each kinematic body that is nearer than 0.06 gives the character its motion, but only when the character moves. A character without gravity thus slid from its platform, and a platform pulled back a character that walked away from its end. Phi adds the motion of the platform after the move, as `move_and_slide` of Godot does (`carrier.rs`). A character that was on a platform also snaps to the ground from outside the ground prediction, so that it stays on a lift that turns back.
   - It takes a step as `WalkStairs` of Jolt Physics does. Rapier uses the step height at `min_width` further on, but it moves the character forward only by its walk. A slow character with a round end is then above the floor, falls back and starts again. In a test with 432 kinds of stairs, speed and step rate, a capsule came to the top of 175. Phi uses the height of the place where the move ends, and the floor at `min_width` further on only tells if the character can stand there. This place is straight into the step, because a walk that is nearly along the edge does not come nearer to the step. If not, there is no step. The contact on this floor gives the height of the step, because a round end on the edge is lower than the step. Without this, a capsule goes up at a step above the limit. The way above the step slides along a wall, so a character that walks into a corner also takes the step. One case still shakes, as before. In a narrow V of a step and a wall, a slow capsule or sphere whose script adds gravity in each step goes up and down at the edge, because the edge is a slope near the limit angle there. A walk that is shorter than the margin does not reach the step, so the character then goes forward by two margins, but not in a jump. A hit that becomes a step is not a wall for `move_and_slide`. Before, each step took the horizontal velocity, and so did some seams between two level floors. The cast for the step height goes to the margin also in a shallow hit (`cast_to_margin`), because the time from the normal of the touch is up to 0.07 too early at the edge of a step.

   `Physics.castShape`, `Physics2D.castShape` and the tool `physics_shape_cast` use the same part of a box, without a margin. A cast can be long, and the part near a long way is large. These casts thus use only the part of the way from the first touch of the bounds of the shape and the box until the bounds leave the box or are fully in it. In a test with about 750,000 random casts to boxes with a half size of up to 1000, the error was at most 0.016 at 20 degrees or more to the surface. At 5 degrees it was up to 0.22. Some of these casts missed: at 1 degree from a gap of 0.0001, and one at 45 degrees from a gap of 0.18, where the cut box had a size of 3.9 x 1 x 3. The ray cast of parry on the Minkowski difference can stop with no hit when the shape is less than about 0.001 from a face of the part. When the cast to a box gives no hit, these casts thus go on with conservative advancement and the contact query of parry (`advance` in `near_part.rs` gives the reason). This does not change a hit that parry finds, and the cast of the character does not use it. In a 3D test with 2,000 places at 45 degrees, 586 casts missed before this correction and none after it. The cast of parry in 2D did not miss in this test. The character uses the full move. In a test with the shorter way, a character went into a wall that was nearly parallel to its move, because the margin can use a contact after the end of the way.

   The copy leaves out the impulses on other bodies, the relative lengths (with `CharacterAutostep::default()`), the attributes for serde and profiling, the doc example and the tests. The default offset and snap of the controller are thus absolute lengths, and Phi sets both. The copy keeps the order of the functions of the original.

   At each upgrade of Rapier, compare the copy with the new file of the new version, and copy the changes of Rapier into it. When a release of Rapier has all these corrections, delete the copy and use the controllers of `rapier2d` and `rapier3d` again. The tests in `dim2/step_tests.rs` and `dim3/step_tests.rs` check that a character takes steps and slopes in the same way to each side. The tests in `dim2/walk_tests.rs` and `dim3/walk_tests.rs` check that a walk on a flat floor has no stop. The tests in `wide_floor_tests.rs` and `margin_tests.rs` of the two dimensions check the margin. The `margin_cast_tests.rs` files check the cast for the height of a step. The tests in `flat_wall_tests.rs`, `turned_wall_tests.rs` and `polygon_wall_tests.rs` check the normal of a flat face. The `stair_*_tests.rs` files check the steps. The tests in `shape_cast_tests.rs` check the shape casts of the scripts. The tests in `overlap_tests.rs` check the push. The `platform_*_tests.rs` files check the moving platforms.

## Alternatives

| Alternative | Why Phi did not take it |
| --- | --- |
| Avian | It is built for Bevy and has no release without Bevy. Phi would need a second ECS. |
| Jolt | The Rust bindings are early and need CMake and a C++ toolchain. Its WebAssembly path is a separate Emscripten project. |
| Box2D v3 (through `boxdd`) | It is 2D only, has low adoption in Rust, and needs a C build step for WebAssembly. Phi would need a second engine for 3D. |
| Box3D | It is alpha C code from June 2026 with no Rust bindings. |
| Phi's own physics | Phi builds features from proven designs. Rapier already gives a solver, a character controller and queries. |
| Deferred script calls, with the result in the next step | Each value comes one step late. The Lukos player reads `is_on_floor()` on the line after `move_and_slide()`, and a camera arm needs its shape cast at once. |

## Consequences

- Each web build grows by up to about 790 kB with gzip. A small test build on 2026-12-06 gave 790.1 kB for both crates together (466.4 kB and 377.8 kB for each crate alone). The cards report the real numbers. The 2D world added about 320 kB to each web build on 2026-12-23.
- `scripts/check-web-dependencies.sh` requires `enhanced-determinism` of `rapier2d` and `rapier3d` in each web build and refuses `rayon` and `simd8`.
- Rapier changes its API often. Version 0.32 moved from nalgebra to glam, 0.35 changed sleeping, and 0.36 broke old snapshots. The version is exact, and each upgrade is its own Tech Debt card. Snapshots are out of scope.
- Rapier 0.36 uses glam 0.33 through `glamx`, and Phi uses glam 0.29. `phi_physics` copies plain `f32` values at the boundary and does no maths there. A later Tech Debt card can move Phi to glam 0.33.
- No outside test proves bit-equal native and WebAssembly results. The physics replay test in CI is the proof. Phi's own trigonometry on the physics path uses `libm`, as Rapier does.
- The script hosts must allow a call back into Rust during a step. The physics resources are out of the `World` during a script step, so no other system can use them then.
- Lukos Path 2 was tuned on Godot physics. Rapier's character controller has a different skin, step and snap, so the values need new tuning.

## Sources

- Rapier on crates.io (version, date, license): https://crates.io/crates/rapier3d, https://crates.io/crates/rapier2d
- Rapier 0.36.1 features: https://docs.rs/crate/rapier3d/0.36.1/features
- Rapier CHANGELOG (glam in 0.32, `PhysicsWorld` in 0.33, sleeping in 0.35, snapshots in 0.36): https://github.com/dimforge/rapier/blob/master/CHANGELOG.md
- Rapier determinism: https://rapier.rs/docs/user_guides/rust/determinism
- parry3d 0.31.1 `enhanced-determinism` feature (glam `libm` and scalar math): https://docs.rs/crate/parry3d/0.31.1/source/Cargo.toml
- Rapier character controller: https://rapier.rs/docs/user_guides/rust/character_controller
- Avian README ("Made with Bevy, for Bevy."): https://github.com/avianphysics/avian
- bevy_rapier: https://github.com/dimforge/bevy_rapier
- Jolt and its Rust bindings: https://github.com/jrouwe/JoltPhysics, https://docs.rs/crate/joltc-sys/latest
- Box2D determinism and `boxdd`: https://box2d.org/posts/2024/08/determinism/, https://crates.io/crates/boxdd
- Announcing Box3D: https://box2d.org/posts/2026/06/announcing-box3d/
- Godot `CharacterBody3D`: https://docs.godotengine.org/en/stable/classes/class_characterbody3d.html
- Godot `PhysicsDirectSpaceState3D`: https://docs.godotengine.org/en/stable/classes/class_physicsdirectspacestate3d.html
