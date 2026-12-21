use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::AssetServer;
use phi_core::World;

use crate::json_path::child_path;
use crate::prepared_models::ready_handle;
use crate::{
    AnimationClip, ClipMarkerTimes, MarkerFileError, MarkerProblem, MarkerTimes, Model,
    ModelInstanceNode, ModelPath, SceneError,
};

/// Checks the `animator` field of a placement at `path` against the ready clips. A clip file
/// that is not ready gives `AssetNotReady`, so that a loader waits for it.
pub(crate) fn check_animator(
    world: &mut World,
    instance: &ModelInstanceNode,
    path: &str,
) -> Result<(), SceneError> {
    let Some(file) = &instance.animator else {
        return Ok(());
    };
    let path = format!("{path}.animator");
    let server = world
        .get_resource_mut::<AssetServer>()
        .ok_or_else(|| SceneError::AssetNotReady(instance.model.to_string()))?;
    let model = ready_model(server, &instance.model)?;
    if !model.has_animator() {
        return Err(at(
            &path,
            MarkerProblem::NoAnimator(instance.model.to_string()),
        ));
    }
    check_clips(
        server,
        &model,
        &instance.model,
        &file.markers,
        &format!("{path}.markers"),
    )?;
    for (clip_file, clips) in &file.clip_files {
        let path = child_path(&format!("{path}.clip_files"), &clip_file.to_string());
        if clip_file == &instance.model {
            return Err(at(&path, MarkerProblem::PlacedModelInClipFiles));
        }
        let model = ready_model(server, clip_file)?;
        check_clips(server, &model, clip_file, clips, &path)?;
    }
    Ok(())
}

fn ready_model(server: &mut AssetServer, path: &ModelPath) -> Result<Arc<Model>, SceneError> {
    let handle = ready_handle::<Model>(server, path.asset_path())?;
    server
        .assets::<Model>()
        .get(handle)
        .cloned()
        .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))
}

fn check_clips(
    server: &mut AssetServer,
    model: &Model,
    file: &ModelPath,
    clips: &ClipMarkerTimes,
    path: &str,
) -> Result<(), SceneError> {
    for (clip, markers) in clips {
        let path = child_path(path, clip);
        let Some((_, clip_path)) = model.clips.iter().find(|(name, _)| name == clip) else {
            let available = if model.clips.is_empty() {
                "no clips".to_owned()
            } else {
                let names: Vec<_> = model.clips.iter().map(|(name, _)| name.as_str()).collect();
                names.join(", ")
            };
            return Err(at(
                &path,
                MarkerProblem::UnknownClip {
                    file: file.to_string(),
                    clip: clip.clone(),
                    available,
                },
            ));
        };
        let handle = ready_handle::<AnimationClip>(server, clip_path)?;
        let length = server
            .assets::<AnimationClip>()
            .get(handle)
            .map(|clip| clip.length)
            .ok_or_else(|| SceneError::AssetNotReady(clip_path.to_string()))?;
        check_markers(markers, length, &path)?;
    }
    Ok(())
}

pub(crate) fn check_markers(
    markers: &BTreeMap<String, MarkerTimes>,
    length: f32,
    path: &str,
) -> Result<(), SceneError> {
    let example = example_time(length);
    for (name, times) in markers {
        if name.is_empty() {
            return Err(at(path, MarkerProblem::EmptyName));
        }
        let path = child_path(path, name);
        for (index, &time) in times.as_slice().iter().enumerate() {
            let path = match times {
                MarkerTimes::One(_) => path.clone(),
                MarkerTimes::Many(_) => format!("{path}[{index}]"),
            };
            if !time.is_finite() {
                return Err(at(&path, MarkerProblem::NotFinite { example, time }));
            }
            if !(0.0..=length).contains(&time) {
                let problem = MarkerProblem::OutOfRange {
                    length,
                    example,
                    time,
                };
                return Err(at(&path, problem));
            }
        }
        let mut sorted = times.as_slice().to_vec();
        sorted.sort_by(f32::total_cmp);
        if let Some(pair) = sorted.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(at(&path, MarkerProblem::SameTime(pair[0])));
        }
    }
    Ok(())
}

/// Half the clip length to two decimals, as a time that the error gives as an example.
fn example_time(length: f32) -> f32 {
    (length * 50.0).round() / 100.0
}

pub(crate) fn at(path: &str, problem: MarkerProblem) -> SceneError {
    SceneError::Markers(Box::new(MarkerFileError {
        path: path.to_owned(),
        problem,
    }))
}
