//! The size and the mass of the parts of a skinned model.

use serde_json::{json, Value};

use super::human_model::{human, skinned_model, Limb};
use super::{assert_near_all, body, number, prefab, project, rig_make, succeeds, written_rig};

const HUMAN_BONES: &str = "Hips,Chest,Head,LeftArm,LeftForeArm,RightArm,RightForeArm,LeftThigh,\
                           LeftShin,RightThigh,RightShin";
/// The part above each part with a joint, for `HUMAN_BONES`.
const ABOVE: [(&str, &str); 10] = [
    ("Chest", "Hips"),
    ("Head", "Chest"),
    ("LeftArm", "Chest"),
    ("LeftForeArm", "LeftArm"),
    ("RightArm", "Chest"),
    ("RightForeArm", "RightArm"),
    ("LeftThigh", "Hips"),
    ("LeftShin", "LeftThigh"),
    ("RightThigh", "Hips"),
    ("RightShin", "RightThigh"),
];
/// In the space of the bones, which is in centimetres.
const NEAR: f64 = 0.01;

/// The parts that the command writes for `bones` of the limbs.
fn parts(test: &str, limbs: &[Limb], bones: &str) -> Vec<Value> {
    let project = project(test, skinned_model(limbs), &prefab(json!([body("Body")])));
    succeeds(&rig_make(
        &project,
        &[
            "--bones",
            bones,
            "--layers",
            "enemy_parts",
            "--mask",
            "world",
        ],
    ));
    written_rig(&project)["parts"].as_array().unwrap().clone()
}

fn part<'a>(parts: &'a [Value], bone: &str) -> &'a Value {
    parts.iter().find(|part| part["bone"] == bone).unwrap()
}

fn assert_radius(parts: &[Value], bone: &str, expected: f64) {
    let radius = number(&part(parts, bone)["shape"]["capsule"]["radius"]);
    assert!(
        (radius - expected).abs() < NEAR,
        "the radius of {bone} is {radius} and not {expected}"
    );
}

fn limb<'a>(limbs: &'a mut [Limb], name: &str) -> &'a mut Limb {
    limbs.iter_mut().find(|limb| limb.name == name).unwrap()
}

#[test]
fn a_human_with_short_hips_gets_the_mass_of_a_human() {
    let parts = parts("human", &human(), HUMAN_BONES);
    let mass = |bone: &str| number(&part(&parts, bone)["mass"]);
    let total: f64 = parts.iter().map(|part| number(&part["mass"])).sum();
    assert!((50.0..=90.0).contains(&total), "the mass is {total} kg");
    for (bone, above) in ABOVE {
        let ratio = (mass(bone) / mass(above)).max(mass(above) / mass(bone));
        assert!(
            ratio <= 20.0,
            "{bone} has {} kg and {above} has {} kg",
            mass(bone),
            mass(above)
        );
    }
}

#[test]
fn the_radius_is_the_mean_distance_of_the_skin_from_the_bone() {
    let parts = parts("skin_radius", &human(), "Head,LeftThigh,LeftShin,LeftFoot");
    assert_radius(&parts, "Head", 9.0);
    assert_radius(&parts, "LeftThigh", 8.5);
    assert_radius(&parts, "LeftShin", 6.0);
    assert_radius(&parts, "LeftFoot", 4.5);
}

#[test]
fn a_part_wider_than_its_bone_is_a_ball_around_the_middle_of_the_bone() {
    let mut limbs = human();
    limb(&mut limbs, "Spine").radius = 0.14;
    let parts = parts("ball", &limbs, "Hips,Chest,LeftThigh,RightThigh");
    let hips = part(&parts, "Hips");
    assert_radius(&parts, "Hips", 14.0);
    let height = number(&hips["shape"]["capsule"]["height"]);
    assert!((height - 28.0).abs() < 2.0 * NEAR, "{hips}");
    assert_near_all(&hips["offset"], &[0.0, 5.0, 0.0]);
}

#[test]
fn the_skin_of_a_bone_with_no_part_goes_to_the_part_above() {
    let mut limbs = human();
    limb(&mut limbs, "Head").units = 1000.0;
    // Neck and Head have the same axis and the same number of vertices.
    let parts = parts("no_part", &limbs, "Neck");
    assert_radius(&parts, "Neck", 7.0);
}

#[test]
fn a_shin_with_no_foot_part_gets_the_skin_of_the_turned_foot() {
    let parts = parts("no_foot", &human(), "LeftShin");
    // The mean of 6 cm for the shin and of the distance of the foot from the line of the shin.
    assert_radius(&parts, "LeftShin", 8.346);
}

#[test]
fn a_part_with_few_vertices_gets_the_radius_of_the_part_above() {
    let mut limbs = human();
    let hand = limb(&mut limbs, "LeftHand");
    hand.rings = 1;
    hand.corners = 7;
    hand.units = 1000.0;
    let parts = parts("few_vertices_on_hand", &limbs, "LeftForeArm,LeftHand");
    // LeftForeArm has a radius of 4.5 cm, and LeftHand is in millimetres.
    assert_radius(&parts, "LeftHand", 45.0);
}

#[test]
fn a_top_part_with_few_vertices_gets_the_radius_of_the_first_part_below() {
    let mut limbs = human();
    limb(&mut limbs, "Hips").rings = 0;
    let parts = parts(
        "no_skin_on_hips",
        &limbs,
        "Hips,Spine,Chest,LeftThigh,RightThigh",
    );
    assert_radius(&parts, "Hips", 13.0);
}

#[test]
fn a_skin_on_the_line_of_the_bone_gives_a_tenth_of_the_length() {
    let mut limbs = human();
    limb(&mut limbs, "Head").radius = 0.0;
    let parts = parts("flat_head", &limbs, "Head");
    assert_radius(&parts, "Head", 2.5);
}
