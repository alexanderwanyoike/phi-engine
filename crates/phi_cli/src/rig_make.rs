//! `phi rig make`: writes the first physics rig of a model into its prefab.

mod args;
mod error;
mod joint_angles;
mod made_rig;
mod model_node;
mod model_source;
mod part_shape;
mod skin_radii;

use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::core::Vec3;
use phi_engine::scene::{parse_prefab_json, Transform3DOverride, PHYSICS_RIG_SCENE_VERSION};
use phi_engine::{ProjectSources, MANIFEST_FILE};
use serde_json::Value;

pub use args::RigMakeArgs;
pub use error::RigMakeError;

use made_rig::MadeRig;
use model_node::model_node;
use model_source::ModelSource;

const RIG_FIELD: &str = "physics_rig";

/// Writes the rig and gives the text for the person.
pub fn run(args: &RigMakeArgs) -> Result<String, RigMakeError> {
    let (project, file) = project_of(&args.prefab)?;
    let sources = ProjectSources::read(&project)?;
    if !sources.manifest.plugins.ragdoll {
        return Err(RigMakeError::RagdollsOff);
    }
    let text = sources
        .prefabs
        .get(&file)
        .ok_or_else(|| RigMakeError::NoPrefab(file.clone()))?;
    check_prefab(&file, text)?;
    let mut prefab: Value = serde_json::from_str(text).expect("the prefab is valid JSON");
    let version = prefab["version"].as_u64().unwrap_or(1);
    if version < u64::from(PHYSICS_RIG_SCENE_VERSION) {
        return Err(RigMakeError::OldVersion {
            prefab: file,
            version,
        });
    }
    let at = model_node(&prefab, &file, args.node.as_deref())?;
    let node = at.node_mut(&mut prefab);
    if node.get(RIG_FIELD).is_some() {
        return Err(RigMakeError::HasRig {
            node: at.name,
            prefab: file,
        });
    }
    let model_file = node["model"].as_str().unwrap_or_default().to_owned();
    let source = ModelSource::load(&project, &model_file)?;
    let made = MadeRig::new(args, &source, &model_file, placement_scale(node))?;
    let rig = &made.file;
    rig.check_fields(
        &format!("prefab {file}: {}", at.path()),
        &sources.manifest.physics.layers,
    )?;
    // The text of the f32 values keeps their short form, such as 0.4. A conversion to a JSON value
    // goes through f64 and gives 0.4000000059604645.
    let rig_text = serde_json::to_string(rig).expect("a rig is JSON");
    node[RIG_FIELD] = serde_json::from_str(&rig_text).expect("the rig text is JSON");
    let mut written = serde_json::to_string_pretty(&prefab).expect("a prefab is JSON");
    written.push('\n');
    check_prefab(&file, &written)?;
    write_in_place(&project.join(&file), &written)?;
    Ok(format!(
        "{}Wrote physics_rig with {} parts onto {} in {file}.\n",
        made.angle_text(),
        rig.parts.len(),
        at.name
    ))
}

/// Writes a new file next to the prefab and then renames it, so that a stop during the write
/// cannot leave half of the prefab of the person.
fn write_in_place(path: &Path, text: &str) -> Result<(), RigMakeError> {
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let new = PathBuf::from(new);
    fs::write(&new, text)
        .and_then(|()| fs::rename(&new, path))
        .map_err(|source| RigMakeError::Write {
            path: path.to_owned(),
            source,
        })
}

/// The project folder of a prefab file, and the path of the prefab in it.
fn project_of(prefab: &Path) -> Result<(PathBuf, String), RigMakeError> {
    let absolute = prefab.canonicalize().map_err(|source| RigMakeError::Io {
        path: prefab.to_owned(),
        source,
    })?;
    let project = absolute
        .ancestors()
        .skip(1)
        .find(|folder| folder.join(MANIFEST_FILE).is_file())
        .ok_or_else(|| RigMakeError::NoProject(prefab.to_owned()))?;
    let parts: Vec<String> = absolute
        .strip_prefix(project)
        .expect("the project is an ancestor")
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    Ok((project.to_owned(), parts.join("/")))
}

/// The checks of the loader for the text of a prefab file.
fn check_prefab(file: &str, text: &str) -> Result<(), RigMakeError> {
    parse_prefab_json(text.as_bytes())
        .map(|_| ())
        .map_err(|error| RigMakeError::Prefab {
            prefab: file.to_owned(),
            cause: error.to_string(),
        })
}

fn placement_scale(node: &Value) -> Vec3 {
    node.get("transform3d")
        .and_then(|transform| serde_json::from_value::<Transform3DOverride>(transform.clone()).ok())
        .and_then(|transform| transform.scale)
        .unwrap_or(Vec3::ONE)
}
