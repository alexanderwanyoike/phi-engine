use std::collections::{BTreeMap, BTreeSet};

use phi_scene::{ClipMarkerTimes, ModelInstanceNode};

/// The marker names of each placed model, with the clips that have each name, from the model
/// placements of the scene and prefab files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct MarkerNames {
    models: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    /// A marker with other times in two placements, for `phi types` to show.
    warnings: Vec<String>,
}

/// The first placement that gave the times of a marker of a clip file.
struct FirstTimes<'a> {
    file: &'a str,
    times: &'a [f32],
}

impl MarkerNames {
    /// The markers of the model placements, each with the path of its file.
    pub(crate) fn collect<'a>(
        placements: impl IntoIterator<Item = (&'a str, &'a ModelInstanceNode)>,
    ) -> Self {
        let mut names = Self::default();
        let mut first: BTreeMap<(String, &str, &str), FirstTimes<'a>> = BTreeMap::new();
        for (file, placement) in placements {
            let Some(animator) = &placement.animator else {
                continue;
            };
            let model = placement.model.to_string();
            let clip_files = std::iter::once((model.clone(), &animator.markers)).chain(
                animator
                    .clip_files
                    .iter()
                    .map(|(path, clips)| (path.to_string(), clips)),
            );
            for (clip_file, clips) in clip_files {
                names.add(&model, clips);
                for (clip, markers) in clips {
                    for (marker, times) in markers {
                        let times = times.as_slice();
                        let key = (clip_file.clone(), clip.as_str(), marker.as_str());
                        match first.get(&key) {
                            None => {
                                first.insert(key, FirstTimes { file, times });
                            }
                            Some(known) if known.times != times => {
                                names.warnings.push(format!(
                                    "{clip_file}: {clip} {marker} is {} in {} and {} in {file}.",
                                    seconds(known.times),
                                    known.file,
                                    seconds(times),
                                ));
                            }
                            Some(_) => {}
                        }
                    }
                }
            }
        }
        names
    }

    fn add(&mut self, model: &str, clips: &ClipMarkerTimes) {
        for (clip, markers) in clips {
            for marker in markers.keys() {
                self.models
                    .entry(model.to_owned())
                    .or_default()
                    .entry(marker.clone())
                    .or_default()
                    .insert(clip.clone());
            }
        }
    }

    pub(crate) fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Writes the `markers` map of `phi-names.d.ts`.
    pub(crate) fn push_typescript(&self, text: &mut String) {
        if self.models.is_empty() {
            text.push_str("    markers: Record<never, never>;\n");
            return;
        }
        text.push_str("    markers: {\n");
        for (model, markers) in &self.models {
            text.push_str("      ");
            text.push_str(&json_string(model));
            text.push_str(": {\n");
            for (marker, clips) in markers {
                text.push_str("        ");
                text.push_str(&json_string(marker));
                text.push_str(": ");
                let clips: Vec<String> = clips.iter().map(|clip| json_string(clip)).collect();
                text.push_str(&clips.join(" | "));
                text.push_str(";\n");
            }
            text.push_str("      };\n");
        }
        text.push_str("    };\n");
    }
}

fn seconds(times: &[f32]) -> String {
    let times: Vec<String> = times.iter().map(ToString::to_string).collect();
    times.join(", ")
}

/// A JSON string is also a TypeScript string literal.
fn json_string(name: &str) -> String {
    serde_json::Value::from(name).to_string()
}
