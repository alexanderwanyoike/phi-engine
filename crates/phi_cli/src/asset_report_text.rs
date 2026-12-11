use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use phi_engine::scene::{ModelBoneReport, ModelReport};

const TREE_PREVIEW: usize = 12;

pub fn report_text(report: &ModelReport) -> String {
    let mut text = String::new();
    let generator = report
        .generator
        .as_ref()
        .map_or_else(String::new, |name| format!(", generator \"{name}\""));
    writeln!(
        text,
        "{} (glTF {}{})",
        report.path, report.version, generator
    )
    .unwrap();
    if let Some(scene) = &report.scene {
        writeln!(
            text,
            "{}: {}, {}, {}",
            scene.label,
            item_count(scene.meshes, "mesh", "meshes"),
            item_count(scene.skins, "skin", "skins"),
            item_count(scene.clips, "clip", "clips")
        )
        .unwrap();
    } else {
        writeln!(
            text,
            "No scene: {}, {}, {}",
            item_count(report.meshes.len(), "mesh", "meshes"),
            item_count(report.skins.len(), "skin", "skins"),
            item_count(report.clips.len(), "clip", "clips")
        )
        .unwrap();
    }
    for skin in &report.skins {
        let name = skin
            .name
            .as_ref()
            .map_or_else(String::new, |name| format!(" \"{name}\""));
        let root = skin.root.as_ref().map_or("none", |node| node.name.as_str());
        let scale = skin
            .root_scale_text()
            .unwrap_or_else(|| "unknown".to_owned());
        let world = skin
            .root_world_scale_text()
            .map_or_else(String::new, |scale| format!(", world scale {scale}"));
        writeln!(
            text,
            "\n{}{}: {} joints (limit {}), root {}, scale {}{} (metres)",
            skin.label, name, skin.joint_count, skin.joint_limit, root, scale, world
        )
        .unwrap();
        write_tree(&mut text, &skin.joints, &report.bones);
    }
    if report.skins.is_empty() && !report.bones.is_empty() {
        writeln!(text, "\nBones:").unwrap();
        write_tree(&mut text, &report.bones, &report.bones);
    }

    writeln!(text, "\nMeshes:").unwrap();
    if report.meshes.is_empty() {
        writeln!(text, "  none").unwrap();
    }
    for mesh in &report.meshes {
        let name = mesh
            .name
            .as_ref()
            .map_or_else(String::new, |name| format!(" \"{name}\""));
        write!(
            text,
            "  {}{}  {} vertices",
            mesh.label, name, mesh.vertex_count
        )
        .unwrap();
        if !mesh.skins.is_empty() {
            write!(
                text,
                "  skinned by {}  {} weights for each vertex",
                mesh.skins.join(", "),
                mesh.weights_per_vertex
            )
            .unwrap();
        }
        text.push('\n');
    }

    writeln!(text, "\nClips:").unwrap();
    if report.clips.is_empty() {
        writeln!(text, "  none").unwrap();
    } else {
        let roots: BTreeSet<_> = report
            .clips
            .iter()
            .flat_map(|clip| &clip.root_motion)
            .map(|motion| motion.joint.as_str())
            .collect();
        let heading = if roots.len() == 1 {
            format!("root motion ({}, horizontal)", roots.first().unwrap())
        } else {
            "root motion (horizontal)".to_owned()
        };
        writeln!(
            text,
            "  {:<12} {:>8} {:>6} {:>6}  {:<16}  {heading}",
            "name", "length", "keys", "fps", "interpolation"
        )
        .unwrap();
        for clip in &report.clips {
            let fps = clip
                .fps
                .map_or_else(|| "-".to_owned(), |fps| format!("{fps:.0}"));
            let interpolation = clip
                .interpolation
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("/");
            let motion = clip
                .root_motion
                .iter()
                .map(|motion| {
                    if roots.len() == 1 && clip.root_motion.len() == 1 {
                        format!("{:.2} m", motion.distance)
                    } else {
                        format!("{} {} {:.2} m", motion.skin, motion.joint, motion.distance)
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                text,
                "  {:<12} {:>6.2} s {:>6} {:>6}  {:<16}  {}",
                clip.name,
                clip.length,
                clip.keys,
                fps,
                if interpolation.is_empty() {
                    "-"
                } else {
                    &interpolation
                },
                if motion.is_empty() { "-" } else { &motion }
            )
            .unwrap();
        }
    }
    if report.warnings.is_empty() {
        writeln!(text, "\nWarnings: none").unwrap();
    } else {
        writeln!(text, "\nWarnings:").unwrap();
        for warning in &report.warnings {
            writeln!(text, "  {warning}").unwrap();
        }
    }
    text
}

fn item_count(count: usize, singular: &str, plural: &str) -> String {
    let noun = if count == 1 { singular } else { plural };
    format!("{count} {noun}")
}

fn write_tree(text: &mut String, included: &[ModelBoneReport], all: &[ModelBoneReport]) {
    let selected: BTreeSet<_> = included.iter().map(|bone| bone.index).collect();
    let parents: BTreeMap<_, _> = all.iter().map(|bone| (bone.index, bone.parent)).collect();
    let mut children = BTreeMap::<Option<usize>, Vec<&ModelBoneReport>>::new();
    for bone in included {
        let mut parent = bone.parent;
        while let Some(index) = parent {
            if selected.contains(&index) {
                break;
            }
            parent = parents.get(&index).copied().flatten();
        }
        children.entry(parent).or_default().push(bone);
    }
    let mut pending: Vec<_> = children
        .remove(&None)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|bone| (bone, 1))
        .collect();
    let mut shown = 0;
    while let Some((bone, depth)) = pending.pop() {
        if shown == TREE_PREVIEW {
            writeln!(
                text,
                "  ... {} more (use --json for all)",
                included.len() - shown
            )
            .unwrap();
            return;
        }
        writeln!(text, "{}{}", "  ".repeat(depth), bone.name).unwrap();
        shown += 1;
        pending.extend(
            children
                .remove(&Some(bone.index))
                .unwrap_or_default()
                .into_iter()
                .rev()
                .map(|child| (child, depth + 1)),
        );
    }
}
