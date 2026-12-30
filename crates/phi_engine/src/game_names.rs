use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use phi_asset::{AssetKind, AssetPath};
use phi_scene::{
    effect_emitter_names, gltf_bone_names, gltf_clip_names, material_kind_of, ModelInstanceNode,
};
use phi_ui::UiAction;

use crate::marker_names::MarkerNames;
use crate::placement_files::PlacementFiles;
use crate::project::{ProjectError, ProjectManifest};
use crate::project_sources::ProjectSources;

const HEADER: &str = r#"// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
"#;

const FOOTER: &str = "  }\n}\n";

/// The names that a project defines, sorted. `phi-names.d.ts` gives them to TypeScript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameNames {
    actions: BTreeSet<String>,
    axes: BTreeSet<String>,
    scenes: BTreeSet<String>,
    layers: BTreeSet<String>,
    render_textures: BTreeSet<String>,
    view_layers: BTreeSet<String>,
    prefabs: BTreeSet<String>,
    models: BTreeSet<String>,
    images: BTreeSet<String>,
    sounds: BTreeSet<String>,
    effects: BTreeSet<String>,
    clips: BTreeMap<String, BTreeSet<String>>,
    /// The node names of each model with an Animator, in depth-first order.
    bones: BTreeMap<String, Vec<String>>,
    markers: MarkerNames,
    /// The cloth names of the `physics_rig` of each placed model, from all its placements.
    cloth: BTreeMap<String, BTreeSet<String>>,
    emitters: BTreeMap<String, BTreeSet<String>>,
    /// The kind of each material: `mesh`, `screen` or `sky`.
    materials: BTreeMap<String, String>,
    /// The `.ktx2` sky light cube files.
    cube_maps: BTreeSet<String>,
    /// The font files of `[ui] fonts`.
    fonts: BTreeSet<String>,
    /// The buses of `[audio.buses]`.
    audio_buses: BTreeSet<String>,
}

impl GameNames {
    /// Collects the names of the manifest, the UI actions, scenes, prefabs, assets, model clips,
    /// the markers of the model placements and effect emitters.
    /// # Errors
    /// Gives an error if a scene or prefab file does not parse, if a model file cannot be read or
    /// its GLB framing or JSON is invalid, or if an effect file cannot be read or is not a valid
    /// effect.
    pub fn from_sources(
        sources: &ProjectSources,
        project_dir: &Path,
    ) -> Result<Self, ProjectError> {
        Self::from_paths(
            &sources.manifest,
            &sources.scenes,
            &sources.prefabs,
            sources.assets.iter().cloned(),
            |path| sources.read_asset(project_dir, path),
        )
    }

    /// The scenes and prefabs are each a path and its text.
    pub(crate) fn from_paths(
        manifest: &ProjectManifest,
        scenes: &BTreeMap<String, String>,
        prefabs: &BTreeMap<String, String>,
        assets: impl IntoIterator<Item = String>,
        read_asset: impl Fn(&str) -> Result<Vec<u8>, ProjectError>,
    ) -> Result<Self, ProjectError> {
        let input = &manifest.input;
        let placements = PlacementFiles::read(scenes, prefabs)?;
        let placements = placements.placements();
        let mut names = Self {
            actions: input
                .actions
                .keys()
                .cloned()
                .chain(UiAction::names().map(str::to_owned))
                .collect(),
            axes: input.axes.keys().cloned().collect(),
            scenes: scenes.keys().cloned().collect(),
            layers: manifest.physics.layers.names().iter().cloned().collect(),
            render_textures: manifest
                .render_textures
                .iter()
                .map(|(_, name, _)| name.to_owned())
                .collect(),
            view_layers: manifest
                .render
                .view_layers
                .names()
                .iter()
                .cloned()
                .collect(),
            prefabs: prefabs.keys().cloned().collect(),
            models: BTreeSet::new(),
            images: BTreeSet::new(),
            sounds: BTreeSet::new(),
            effects: BTreeSet::new(),
            clips: BTreeMap::new(),
            bones: BTreeMap::new(),
            markers: MarkerNames::collect(placements.iter().copied()),
            cloth: cloth_names(&placements),
            emitters: BTreeMap::new(),
            materials: BTreeMap::new(),
            cube_maps: BTreeSet::new(),
            fonts: manifest.ui.fonts.iter().cloned().collect(),
            audio_buses: manifest
                .audio
                .buses()
                .keys()
                .map(|name| name.as_str().to_owned())
                .collect(),
        };
        for path in assets {
            let Ok(asset) = AssetPath::new(&path) else {
                continue;
            };
            if asset.label().is_some() || asset.file().as_str() != path {
                continue;
            }
            match asset.kind() {
                Ok(AssetKind::Model) => {
                    let bytes = read_asset(&path)?;
                    let clips =
                        gltf_clip_names(&bytes).map_err(|source| ProjectError::ClipNames {
                            path: path.clone(),
                            source,
                        })?;
                    names
                        .clips
                        .insert(path.clone(), clips.into_iter().collect());
                    let bones =
                        gltf_bone_names(&bytes).map_err(|source| ProjectError::BoneNames {
                            path: path.clone(),
                            source,
                        })?;
                    if let Some(bones) = bones {
                        names.bones.insert(path.clone(), bones);
                    }
                    names.models.insert(path)
                }
                Ok(AssetKind::Image) => names.images.insert(path),
                Ok(AssetKind::Sound) => names.sounds.insert(path),
                Ok(AssetKind::Effect) => {
                    let bytes = read_asset(&path)?;
                    let emitters =
                        effect_emitter_names(&bytes, &asset).map_err(ProjectError::EmitterNames)?;
                    names
                        .emitters
                        .insert(path.clone(), emitters.into_iter().collect());
                    names.effects.insert(path)
                }
                Ok(AssetKind::Material) => {
                    let bytes = read_asset(&path)?;
                    let kind =
                        material_kind_of(&bytes, &asset).map_err(ProjectError::MaterialKinds)?;
                    names.materials.insert(path, kind.to_string()).is_none()
                }
                Ok(AssetKind::CubeMap) => names.cube_maps.insert(path),
                Ok(AssetKind::Shader) | Err(_) => continue,
            };
        }
        Ok(names)
    }

    /// The markers that two placements give other times, as warnings for `phi types`.
    pub fn warnings(&self) -> &[String] {
        self.markers.warnings()
    }

    /// The text of `phi-names.d.ts`. The same names always give the same text.
    pub fn to_typescript(&self) -> String {
        let mut text = String::from(HEADER);
        for (kind, names) in [
            ("actions", &self.actions),
            ("axes", &self.axes),
            ("scenes", &self.scenes),
            ("layers", &self.layers),
            ("renderTextures", &self.render_textures),
            ("viewLayers", &self.view_layers),
            ("prefabs", &self.prefabs),
            ("models", &self.models),
            ("images", &self.images),
            ("sounds", &self.sounds),
            ("effects", &self.effects),
        ] {
            push_name_union(&mut text, kind, names);
        }
        let clips = self
            .clips
            .iter()
            .map(|(model, names)| (model, names.iter()));
        push_name_map(&mut text, "clips", clips);
        let bones = self
            .bones
            .iter()
            .map(|(model, names)| (model, names.iter()));
        push_name_map(&mut text, "bones", bones);
        self.markers.push_typescript(&mut text);
        let cloth = self
            .cloth
            .iter()
            .map(|(model, names)| (model, names.iter()));
        push_name_map(&mut text, "cloth", cloth);
        let emitters = self
            .emitters
            .iter()
            .map(|(effect, names)| (effect, names.iter()));
        push_name_map(&mut text, "emitters", emitters);
        let materials = self
            .materials
            .iter()
            .map(|(material, kind)| (material, std::iter::once(kind)));
        push_name_map(&mut text, "materials", materials);
        push_name_union(&mut text, "cubeMaps", &self.cube_maps);
        push_name_union(&mut text, "fonts", &self.fonts);
        push_name_union(&mut text, "audioBuses", &self.audio_buses);
        text.push_str(FOOTER);
        text
    }
}

fn cloth_names(placements: &[(&str, &ModelInstanceNode)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut models: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, placement) in placements {
        let Some(rig) = &placement.physics_rig else {
            continue;
        };
        if rig.cloth.is_empty() {
            continue;
        }
        let names = models.entry(placement.model.to_string()).or_default();
        names.extend(rig.cloth.iter().map(|piece| piece.name.clone()));
    }
    models
}

/// Writes `kind` as a union of `names`, or `never` when there are none.
fn push_name_union(text: &mut String, kind: &str, names: &BTreeSet<String>) {
    text.push_str("    ");
    text.push_str(kind);
    text.push(':');
    if names.is_empty() {
        text.push_str(" never");
    }
    // A JSON string is also a TypeScript string literal.
    for name in names {
        text.push_str("\n      | ");
        text.push_str(&serde_json::Value::from(name.as_str()).to_string());
    }
    text.push_str(";\n");
}

/// Writes a map from each model, effect or material path to a union of its names.
///
/// The paths and names come as concrete iterators. Do not use a generic `&N: IntoIterator` bound here:
/// on macOS, `objc2` has a recursive `IntoIterator` impl, and rustc stops with E0275.
fn push_name_map<'a, N>(
    text: &mut String,
    kind: &str,
    files: impl ExactSizeIterator<Item = (&'a String, N)>,
) where
    N: Iterator<Item = &'a String>,
{
    text.push_str("    ");
    text.push_str(kind);
    if files.len() == 0 {
        text.push_str(": Record<never, never>;\n");
        return;
    }
    text.push_str(": {\n");
    for (file, names) in files {
        text.push_str("      ");
        text.push_str(&serde_json::Value::from(file.as_str()).to_string());
        text.push_str(": ");
        let mut empty = true;
        for name in names {
            if !empty {
                text.push_str(" | ");
            }
            empty = false;
            text.push_str(&serde_json::Value::from(name.as_str()).to_string());
        }
        if empty {
            text.push_str("never");
        }
        text.push_str(";\n");
    }
    text.push_str("    };\n");
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::project::parse_manifest;

    fn sources(manifest_text: &str, scenes: &[&str]) -> ProjectSources {
        ProjectSources {
            manifest_text: manifest_text.to_owned(),
            manifest: parse_manifest(manifest_text).expect("a valid phi.toml"),
            scenes: scenes
                .iter()
                .map(|&path| (path.to_owned(), EMPTY_SCENE.to_owned()))
                .collect(),
            prefabs: BTreeMap::new(),
            fonts: BTreeMap::new(),
            assets: BTreeSet::new(),
        }
    }

    fn names(manifest_text: &str, scenes: &[&str]) -> String {
        GameNames::from_sources(&sources(manifest_text, scenes), Path::new("."))
            .unwrap()
            .to_typescript()
    }

    const EMPTY_SCENE: &str = r#"{ "version": 23, "entities": [] }"#;
    const HERO: &str = "assets/models/hero.glb";

    /// A scene file with one placement of the hero model and its animator field.
    fn hero_scene(animator: &str) -> String {
        format!(
            r#"{{ "version": 23, "entities": [{{ "model": "{HERO}", "animator": {animator} }}] }}"#
        )
    }

    /// A prefab file with one placement of the hero model and its animator field.
    fn hero_prefab(animator: &str) -> String {
        format!(r#"{{ "version": 23, "root": {{ "model": "{HERO}", "animator": {animator} }} }}"#)
    }

    /// The names of a game with these scene and prefab files, each a path and its text.
    fn placement_names(
        scenes: &[(&str, &str)],
        prefabs: &[(&str, &str)],
    ) -> Result<String, ProjectError> {
        let texts = |files: &[(&str, &str)]| -> BTreeMap<String, String> {
            files
                .iter()
                .map(|&(path, text)| (path.to_owned(), text.to_owned()))
                .collect()
        };
        let mut sources = sources("[project]\nname = 'Game'\n", &[]);
        sources.scenes = texts(scenes);
        sources.prefabs = texts(prefabs);
        GameNames::from_sources(&sources, Path::new(".")).map(|names| names.to_typescript())
    }

    #[test]
    fn the_markers_of_a_placed_model_give_the_clips_that_have_each_name() {
        let scene = hero_scene(
            r#"{
                "markers": { "Run": { "step": [0.1, 0.5] }, "Walk": { "step": 0.2, "say \"hi\"": 0.3 } },
                "clip_files": { "assets/models/moves.glb": { "Throw": { "release": 0.3 } } }
            }"#,
        );
        let text = placement_names(&[("scenes/main.scn", &scene)], &[]).unwrap();
        assert!(
            text.contains(
                r#"    markers: {
      "assets/models/hero.glb": {
        "release": "Throw";
        "say \"hi\"": "Walk";
        "step": "Run" | "Walk";
      };
    };
"#
            ),
            "{text}"
        );
    }

    #[test]
    fn a_marker_of_two_files_has_the_clips_of_both() {
        let scene = hero_scene(r#"{ "markers": { "Run": { "contact": 0.2 } } }"#);
        let prefab = hero_prefab(r#"{ "markers": { "Punch": { "contact": 0.4 } } }"#);
        let text = placement_names(
            &[("scenes/main.scn", &scene)],
            &[("prefabs/hero.pfb", &prefab)],
        )
        .unwrap();
        assert!(
            text.contains("      \"assets/models/hero.glb\": {\n        \"contact\": \"Punch\" | \"Run\";\n      };\n"),
            "{text}"
        );
    }

    /// A prefab file with one placement of the hero model with a rig with these pieces of cloth.
    fn cloth_prefab(pieces: &[&str]) -> String {
        let cloth: Vec<serde_json::Value> = pieces
            .iter()
            .map(|name| {
                serde_json::json!({ "name": name, "bones": ["A_0_0", "A_0_1"], "columns": 2, "pinned_rows": 1 })
            })
            .collect();
        let rig = serde_json::json!({ "layers": [], "mask": [], "cloth": cloth });
        format!(r#"{{ "version": 25, "root": {{ "model": "{HERO}", "physics_rig": {rig} }} }}"#)
    }

    #[test]
    fn a_model_in_two_prefabs_has_the_cloth_names_of_both() {
        let first = cloth_prefab(&["tail_a"]);
        let second = cloth_prefab(&["tail_a", "cape"]);
        let text = placement_names(
            &[],
            &[("prefabs/a.pfb", &first), ("prefabs/b.pfb", &second)],
        )
        .unwrap();
        assert!(
            text.contains(&format!(
                "    cloth: {{\n      \"{HERO}\": \"cape\" | \"tail_a\";\n    }};\n"
            )),
            "{text}"
        );
    }

    #[test]
    fn a_placement_with_no_rig_or_no_cloth_gives_no_cloth_names() {
        let scene = hero_scene("{}");
        let prefab = format!(
            r#"{{ "version": 25, "root": {{ "model": "{HERO}", "physics_rig": {{ "layers": [], "mask": [], "parts": [] }} }} }}"#
        );
        let text = placement_names(
            &[("scenes/main.scn", &scene)],
            &[("prefabs/a.pfb", &prefab)],
        )
        .unwrap();
        assert!(
            text.contains("    cloth: Record<never, never>;\n"),
            "{text}"
        );
    }

    #[test]
    fn the_same_markers_always_give_the_same_text_and_warnings() {
        let scene = hero_scene(
            r#"{ "markers": { "Run": { "a": 0.1, "b": 0.2, "c": 0.3, "d": 0.4, "e": 0.5 } } }"#,
        );
        let prefab = hero_prefab(r#"{ "markers": { "Run": { "a": 0.2, "c": 0.1, "e": 0.3 } } }"#);
        let scenes = [("scenes/main.scn", scene.as_str())];
        let prefabs = [("prefabs/hero.pfb", prefab.as_str())];
        let read = || {
            let mut sources = sources("[project]\nname = 'Game'\n", &[]);
            sources.scenes = scenes
                .iter()
                .map(|&(path, text)| (path.to_owned(), text.to_owned()))
                .collect();
            sources.prefabs = prefabs
                .iter()
                .map(|&(path, text)| (path.to_owned(), text.to_owned()))
                .collect();
            let names = GameNames::from_sources(&sources, Path::new(".")).unwrap();
            (names.to_typescript(), names.warnings().to_vec())
        };
        let first = read();
        assert_eq!(first.1.len(), 3, "{:?}", first.1);
        for _ in 0..8 {
            assert_eq!(read(), first);
        }
    }

    #[test]
    fn a_project_with_no_markers_has_an_empty_marker_map() {
        let text = placement_names(&[("scenes/main.scn", &hero_scene("{}"))], &[]).unwrap();
        assert!(
            text.contains("    markers: Record<never, never>;\n"),
            "{text}"
        );
    }

    #[test]
    fn a_bad_scene_file_stops_the_names_with_its_file_and_json_path() {
        let scene = hero_scene(r#"{ "markers": { "Run": { "step": "soon" } } }"#);
        let error = placement_names(&[("scenes/main.scn", &scene)], &[]).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("scenes/main.scn"), "{message}");
        assert!(
            message.contains("entities[0].animator.markers.Run.step"),
            "{message}"
        );
    }

    #[test]
    fn a_bad_prefab_file_stops_the_names_with_its_file_and_json_path() {
        let prefab = hero_prefab(r#"{ "markers": { "Run": { "step": "soon" } } }"#);
        let error = placement_names(&[], &[("prefabs/hero.pfb", &prefab)]).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("prefabs/hero.pfb"), "{message}");
        assert!(
            message.contains("root.animator.markers.Run.step"),
            "{message}"
        );

        let prefab = prefab.replace(r#""version": 23"#, r#""version": "23""#);
        let error = placement_names(&[], &[("prefabs/hero.pfb", &prefab)]).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("prefabs/hero.pfb: version: "), "{message}");
    }

    /// The names of a game with only these asset files, each a path and its JSON text.
    fn file_names(files: &[(&str, &str)]) -> Result<String, ProjectError> {
        let files: BTreeMap<String, String> = files
            .iter()
            .map(|&(path, text)| (path.to_owned(), text.to_owned()))
            .collect();
        GameNames::from_paths(
            &parse_manifest("[project]\nname = 'Game'\n").expect("a valid phi.toml"),
            &BTreeMap::new(),
            &BTreeMap::new(),
            files.keys().cloned(),
            |path| Ok(files[path].clone().into_bytes()),
        )
        .map(|names| names.to_typescript())
    }

    #[test]
    fn game_names_list_effects_and_emitters() {
        let text = file_names(&[
            (
                "assets/effects/wraith-ink.vfx",
                r#"{ "emitters": [{ "name": "trail", "lifetime": 1 }, { "name": "plume", "lifetime": 1 }] }"#,
            ),
            (
                "assets/effects/hit-burst.vfx",
                r#"{ "emitters": [{ "name": "shards", "lifetime": 1 }] }"#,
            ),
        ])
        .unwrap();
        assert!(
            text.contains(
                "    effects:\n      | \"assets/effects/hit-burst.vfx\"\n      | \"assets/effects/wraith-ink.vfx\";\n"
            ),
            "{text}"
        );
        assert!(
            text.contains(
                "    emitters: {\n      \"assets/effects/hit-burst.vfx\": \"shards\";\n      \"assets/effects/wraith-ink.vfx\": \"plume\" | \"trail\";\n    };\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_bad_effect_file_stops_the_names_with_its_path_and_field() {
        let result = file_names(&[(
            "assets/effects/hit-burst.vfx",
            r#"{ "emitters": [{ "name": "shards", "lifetime": 1, "spred_degrees": 30 }] }"#,
        )]);
        assert!(result.is_err(), "{result:?}");
        assert_eq!(
            result.unwrap_err().to_string(),
            r#"cannot read the emitter names: assets/effects/hit-burst.vfx: the file is not a valid Effect: emitters[0]: unknown field "spred_degrees". Did you mean "spread_degrees"?"#
        );
    }

    #[test]
    fn game_names_map_each_material_to_its_kind() {
        let text = file_names(&[
            (
                "assets/materials/stone.mat",
                r#"{ "kind": "mesh", "shader": "assets/shaders/stone.wesl" }"#,
            ),
            (
                "assets/materials/space-sky.mat",
                r#"{ "kind": "sky", "shader": "assets/shaders/space-sky.wesl" }"#,
            ),
            (
                "assets/materials/crt.mat",
                r#"{ "kind": "screen", "stage": "after-tonemap", "shader": "assets/shaders/crt.wesl" }"#,
            ),
        ])
        .unwrap();
        assert!(
            text.contains(concat!(
                "    materials: {\n",
                "      \"assets/materials/crt.mat\": \"screen\";\n",
                "      \"assets/materials/space-sky.mat\": \"sky\";\n",
                "      \"assets/materials/stone.mat\": \"mesh\";\n",
                "    };\n",
            )),
            "{text}"
        );
    }

    #[test]
    fn game_names_list_the_cube_maps_after_the_materials() {
        let text = file_names(&[
            ("assets/sky/storm-specular.ktx2", ""),
            ("assets/sky/storm-diffuse.ktx2", ""),
        ])
        .unwrap();
        assert!(
            text.contains(concat!(
                "    materials: Record<never, never>;\n",
                "    cubeMaps:\n",
                "      | \"assets/sky/storm-diffuse.ktx2\"\n",
                "      | \"assets/sky/storm-specular.ktx2\";\n",
            )),
            "{text}"
        );
    }

    #[test]
    fn game_names_list_the_fonts_of_phi_toml_sorted_after_the_cube_maps() {
        let manifest = concat!(
            "[project]\nname = 'Game'\n",
            "[ui]\nfonts = ['fonts/Exo2-Regular.ttf', 'fonts/Bangers-Regular.ttf']\n",
        );
        let first = names(manifest, &[]);
        assert!(
            first.contains(concat!(
                "    cubeMaps: never;\n",
                "    fonts:\n",
                "      | \"fonts/Bangers-Regular.ttf\"\n",
                "      | \"fonts/Exo2-Regular.ttf\";\n",
            )),
            "{first}"
        );
        assert_eq!(names(manifest, &[]), first);
    }

    #[test]
    fn game_names_list_the_audio_buses_of_phi_toml_sorted_after_the_fonts() {
        let manifest = concat!(
            "[project]\nname = 'Game'\n",
            "[audio.buses]\nmusic = { volume = 0.8 }\neffects = {}\n",
        );
        let first = names(manifest, &[]);
        assert!(
            first.contains(concat!(
                "    fonts: never;\n",
                "    audioBuses:\n",
                "      | \"effects\"\n",
                "      | \"music\";\n",
            )),
            "{first}"
        );
        assert_eq!(names(manifest, &[]), first);
    }

    #[test]
    fn a_project_with_no_materials_has_an_empty_material_map() {
        let text = file_names(&[]).unwrap();
        assert!(
            text.contains("    materials: Record<never, never>;\n"),
            "{text}"
        );
    }

    #[test]
    fn a_bad_material_file_stops_the_names_with_its_path_and_field() {
        let result = file_names(&[(
            "assets/materials/stone.mat",
            r#"{ "kind": "mesh", "shader": "assets/shaders/stone.wesl", "passes": [{ "shader": "assets/shaders/ink.wesl", "cull": "frnt" }] }"#,
        )]);
        assert!(result.is_err(), "{result:?}");
        assert_eq!(
            result.unwrap_err().to_string(),
            "cannot read the material kinds: assets/materials/stone.mat: the file is not a valid Material: passes[0].cull: unknown variant `frnt`, expected one of `back`, `front`, `none` at line 1 column 121"
        );
    }

    /// The same impl as `objc2::rc::Retained`, so the Linux build finds the E0275 of macOS.
    struct Retained<T>(T);

    impl<'a, T> IntoIterator for &'a Retained<T>
    where
        &'a T: IntoIterator,
    {
        type Item = <&'a T as IntoIterator>::Item;
        type IntoIter = <&'a T as IntoIterator>::IntoIter;

        fn into_iter(self) -> Self::IntoIter {
            (&self.0).into_iter()
        }
    }

    #[test]
    fn the_names_file_builds_with_a_recursive_into_iterator_impl_in_the_crate() {
        let wrapped = Retained(vec!["Idle".to_owned()]);
        assert_eq!((&wrapped).into_iter().count(), 1);
        let text = names(GAME, &["scenes/main.scn"]);
        assert!(text.contains("    clips: Record<never, never>;"));
        assert!(text.contains("    bones: Record<never, never>;"));
    }

    const GAME: &str = r#"
[project]
name = "Game"
entry_scene = "scenes/main.scn"

[input.actions]
jump = [{ device = "key", code = "Space" }]
dash = [{ device = "key", code = "Shift" }]

[input.axes.move_x]
positive = [{ device = "key", code = "D" }]
negative = [{ device = "key", code = "A" }]
"#;

    #[test]
    fn render_texture_and_view_layer_names_come_from_the_manifest() {
        let text = names(
            "[project]\nname = 'Game'\n[render]\nview_layers = ['portal', 'minimap']\n[render_textures.portal-view]\nscale = 0.5\n[render_textures.map]\nsize = [256, 128]\n",
            &[],
        );
        assert!(
            text.contains("    renderTextures:\n      | \"map\"\n      | \"portal-view\";"),
            "{text}"
        );
        assert!(
            text.contains(
                "    viewLayers:\n      | \"default\"\n      | \"minimap\"\n      | \"portal\";"
            ),
            "{text}"
        );
    }

    #[test]
    fn layer_names_come_from_the_project_and_have_stable_order() {
        let manifest = "[project]\nname = 'Game'\n[physics]\nlayers = ['world', 'props']\n";
        let text = names(manifest, &[]);
        assert!(
            text.contains("    layers:\n      | \"props\"\n      | \"world\";"),
            "{text}"
        );
    }

    #[test]
    fn the_file_lists_each_kind_of_name_in_sorted_order() {
        let text = names(GAME, &["scenes/title.scn", "scenes/main.scn"]);
        assert_eq!(
            text,
            r#"// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "dash"
      | "jump"
      | "pause"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_x";
    scenes:
      | "scenes/main.scn"
      | "scenes/title.scn";
    layers:
      | "default";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs: never;
    models: never;
    images: never;
    sounds: never;
    effects: never;
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: Record<never, never>;
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
"#
        );
    }

    #[test]
    fn the_ui_actions_are_names_also_when_phi_toml_has_no_actions() {
        let text = names("[project]\nname = 'Game'\n", &[]);
        for action in phi_ui::UiAction::names() {
            assert!(
                text.contains(&format!("| \"{action}\"")),
                "{action}: {text}"
            );
        }
    }

    #[test]
    fn a_kind_with_no_names_is_never() {
        let text = names("[project]\nname = 'Game'\n", &[]);
        assert!(text.contains("    axes: never;\n"), "{text}");
        assert!(text.contains("    scenes: never;\n"), "{text}");
        assert!(text.contains("    prefabs: never;\n"), "{text}");
    }

    #[test]
    fn a_name_is_a_json_string() {
        let manifest = "[project]\nname = 'Game'\n[input.actions]\n'say \"hi\" \\ now' = []\n";
        let text = names(manifest, &[]);
        assert!(
            text.contains(r#"      | "say \"hi\" \\ now""#),
            "the name is not escaped: {text}"
        );
    }

    #[test]
    fn the_same_project_always_gives_the_same_text() {
        // phi.toml keeps the actions in a HashMap, so each parse can give another order.
        let first = names(GAME, &["scenes/main.scn"]);
        for _ in 0..8 {
            assert_eq!(names(GAME, &["scenes/main.scn"]), first);
        }
    }
}
