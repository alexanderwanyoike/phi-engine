//! The 2D physics. It compiles the shared files with the 2D module `dim`.

// `dim3.rs` gives the reason for the explicit paths.
#[path = "shared/body.rs"]
mod body;
#[path = "shared/carrier.rs"]
mod carrier;
#[path = "shared/character_controller.rs"]
mod character_controller;
#[path = "shared/character_move.rs"]
mod character_move;
#[path = "shared/collider.rs"]
mod collider;
#[path = "shared/collider_debug.rs"]
mod collider_debug;
#[path = "shared/compound_colliders.rs"]
mod compound_colliders;
#[path = "dim/dim_2d.rs"]
mod dim;
#[path = "shared/drives.rs"]
mod drives;
#[path = "shared/event_collector.rs"]
mod event_collector;
#[path = "shared/excepted_pairs.rs"]
mod excepted_pairs;
#[path = "shared/flat_face.rs"]
mod flat_face;
#[path = "shared/floating.rs"]
mod floating;
#[path = "shared/ground_contacts.rs"]
mod ground_contacts;
#[path = "shared/joined_dimension.rs"]
mod joined_dimension;
#[path = "shared/joint_lines.rs"]
mod joint_lines;
#[path = "shared/joints.rs"]
mod joints;
#[path = "shared/kinematic_sleep.rs"]
mod kinematic_sleep;
#[path = "shared/loose_joint.rs"]
mod loose_joint;
#[path = "shared/margin_cast.rs"]
mod margin_cast;
#[path = "shared/near_part.rs"]
mod near_part;
#[path = "shared/physics_plugin.rs"]
mod physics_plugin;
#[path = "shared/physics_world.rs"]
mod physics_world;
#[path = "shared/push_out.rs"]
mod push_out;
#[path = "shared/ray_query.rs"]
mod ray_query;
#[path = "shared/refused_mix.rs"]
mod refused_mix;
#[path = "shared/shape_query.rs"]
mod shape_query;
#[path = "shared/teleports.rs"]
mod teleports;

#[cfg(test)]
mod absent_collider_tests;
#[cfg(test)]
mod angle_tests;
#[cfg(test)]
mod character_scene;
#[cfg(test)]
#[path = "shared/character_teleport_tests.rs"]
mod character_teleport_tests;
#[cfg(test)]
mod collider_colour_tests;
#[cfg(test)]
mod compound_tests;
#[cfg(test)]
#[path = "shared/contact_change_tests.rs"]
mod contact_change_tests;
#[cfg(test)]
#[path = "shared/contact_event_tests.rs"]
mod contact_event_tests;
#[cfg(test)]
#[path = "shared/contact_scene.rs"]
mod contact_scene;
#[cfg(test)]
mod deep_overlap_tests;
#[cfg(test)]
#[path = "shared/exact_touch_tests.rs"]
mod exact_touch_tests;
#[cfg(test)]
#[path = "shared/excepted_character_tests.rs"]
mod excepted_character_tests;
#[cfg(test)]
#[path = "shared/excepted_pair_tests.rs"]
mod excepted_pair_tests;
#[cfg(test)]
#[path = "shared/flat_wall_tests.rs"]
mod flat_wall_tests;
#[cfg(test)]
mod floating_tests;
#[cfg(test)]
mod gravity_tests;
#[cfg(test)]
mod impulse_point_tests;
#[cfg(test)]
mod joined_dimension_tests;
#[cfg(test)]
mod joint_debug_tests;
#[cfg(test)]
mod joint_doll;
#[cfg(test)]
mod joint_doll_tests;
#[cfg(test)]
mod joint_panel;
#[cfg(test)]
#[path = "shared/joint_scene.rs"]
mod joint_scene;
#[cfg(test)]
mod joint_teleport_tests;
#[cfg(test)]
mod joint_tests;
#[cfg(test)]
mod kinematic_tests;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod margin_cast_tests;
#[cfg(test)]
mod margin_tests;
#[cfg(test)]
mod mirror_tests;
#[cfg(test)]
mod overlap_tests;
#[cfg(test)]
mod parent_tests;
#[cfg(test)]
mod part_tests;
#[cfg(test)]
#[path = "shared/platform_carry_tests.rs"]
mod platform_carry_tests;
#[cfg(test)]
#[path = "shared/platform_crush_tests.rs"]
mod platform_crush_tests;
#[cfg(test)]
#[path = "shared/platform_hold_tests.rs"]
mod platform_hold_tests;
#[cfg(test)]
#[path = "shared/platform_leave_tests.rs"]
mod platform_leave_tests;
#[cfg(test)]
#[path = "shared/platform_scene.rs"]
mod platform_scene;
#[cfg(test)]
#[path = "shared/platform_tree_tests.rs"]
mod platform_tree_tests;
#[cfg(test)]
mod polygon_tests;
#[cfg(test)]
mod polygon_wall_tests;
#[cfg(test)]
mod push_path_tests;
#[cfg(test)]
#[path = "shared/release_scene.rs"]
mod release_scene;
#[cfg(test)]
#[path = "shared/release_teleport_tests.rs"]
mod release_teleport_tests;
#[cfg(test)]
#[path = "shared/release_tests.rs"]
mod release_tests;
#[cfg(test)]
mod same_shape_tests;
#[cfg(test)]
mod scene;
#[cfg(test)]
mod shape_cast_tests;
#[cfg(test)]
#[path = "shared/stair_limit_tests.rs"]
mod stair_limit_tests;
#[cfg(test)]
#[path = "shared/stair_move_tests.rs"]
mod stair_move_tests;
#[cfg(test)]
#[path = "shared/stair_result_tests.rs"]
mod stair_result_tests;
#[cfg(test)]
#[path = "shared/stair_scene.rs"]
mod stair_scene;
#[cfg(test)]
#[path = "shared/stair_speed_tests.rs"]
mod stair_speed_tests;
#[cfg(test)]
mod step_tests;
#[cfg(test)]
#[path = "shared/still_kinematic_tests.rs"]
mod still_kinematic_tests;
#[cfg(test)]
mod turning_tests;
#[cfg(test)]
mod unit_square;
#[cfg(test)]
mod valley_tests;
#[cfg(test)]
mod walk_tests;
#[cfg(test)]
mod wall_tests;
#[cfg(test)]
mod wide_floor_tests;
#[cfg(test)]
mod world_tests;

pub use character_move::{CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision};
pub use physics_plugin::PhysicsPlugin;
pub use physics_world::PhysicsWorld;
pub use ray_query::{PhysicsQueryError, QueryOptions, RayHit, RayQuery};
pub use shape_query::{ShapeCastQuery, ShapeOverlapQuery};
