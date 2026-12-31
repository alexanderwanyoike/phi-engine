//! The 3D physics. It compiles the shared files with the 3D module `dim`.

// A file that comes from `#[path]` looks for its child modules in its own folder. So the shared
// files and `dim_3d.rs` name each child with an explicit path.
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
#[path = "dim/dim_3d.rs"]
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
mod rest_overlap;
#[path = "shared/shape_query.rs"]
mod shape_query;
#[path = "shared/teleports.rs"]
mod teleports;

#[cfg(test)]
mod advance_tests;
#[cfg(test)]
mod character_scene;
#[cfg(test)]
#[path = "shared/character_teleport_tests.rs"]
mod character_teleport_tests;
#[cfg(test)]
mod cloth_attach_tests;
#[cfg(test)]
mod cloth_contact_tests;
#[cfg(test)]
mod cloth_surface_tests;
#[cfg(test)]
mod cloth_teleport_tests;
#[cfg(test)]
mod cloth_tests;
#[cfg(test)]
mod collider_debug_tests;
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
mod dimension_tests;
#[cfg(test)]
mod event_tests;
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
mod floor_tests;
#[cfg(test)]
mod gravity_tests;
#[cfg(test)]
mod impulse_point_tests;
#[cfg(test)]
mod joined_dimension_tests;
#[cfg(test)]
mod joint_change_tests;
#[cfg(test)]
mod joint_contact_tests;
#[cfg(test)]
mod joint_debug_tests;
#[cfg(test)]
mod joint_doll;
#[cfg(test)]
mod joint_doll_tests;
#[cfg(test)]
mod joint_drive_tests;
#[cfg(test)]
mod joint_kind_tests;
#[cfg(test)]
mod joint_motion_tests;
#[cfg(test)]
mod joint_panel;
#[cfg(test)]
#[path = "shared/joint_scene.rs"]
mod joint_scene;
#[cfg(test)]
mod joint_teleport_tests;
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
mod platform_turn_tests;
#[cfg(test)]
mod push_path_tests;
#[cfg(test)]
mod query_tests;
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
mod rest_overlap_tests;
#[cfg(test)]
mod rig_pair_tests;
#[cfg(test)]
mod settled_tests;
#[cfg(test)]
mod shape_cast_tests;
#[cfg(test)]
mod stair_angle_tests;
#[cfg(test)]
mod stair_corner_tests;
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
mod tests;
#[cfg(test)]
mod turned_wall_tests;
#[cfg(test)]
mod turning_tests;
#[cfg(test)]
mod valley_tests;
#[cfg(test)]
mod walk_tests;
#[cfg(test)]
mod wall_tests;
#[cfg(test)]
mod wide_floor_tests;

pub use character_move::{CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision};
pub use physics_plugin::PhysicsPlugin;
pub use physics_world::PhysicsWorld;
pub use ray_query::{PhysicsQueryError, QueryOptions, RayHit, RayQuery};
pub use rest_overlap::colliders_overlap;
pub use shape_query::{ShapeCastQuery, ShapeOverlapQuery};
