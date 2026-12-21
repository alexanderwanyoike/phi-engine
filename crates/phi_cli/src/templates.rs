//! The project templates in the `phi` binary, and `phi new`, which copies one of them.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use phi_engine::scene::parse_json_file;
use phi_engine::{ProjectSources, NAMES_FILE};
use rust_embed::RustEmbed;
use serde_json::Value;

use crate::new_project_error::NewProjectError;
use crate::package_name::package_name;

pub const DEFAULT_TEMPLATE: &str = "2d";

/// The `templates` folder of the repository. Local runs of a template make `node_modules` and
/// `.phi`, and these must not go into the binary.
#[derive(RustEmbed)]
#[folder = "../../templates/"]
#[exclude = "*/node_modules/*"]
#[exclude = "*/.phi/*"]
#[exclude = "*/phi-names.d.ts"]
struct TemplateFiles;

pub struct TemplateInfo {
    pub name: String,
    pub description: String,
}

fn template_names() -> Vec<String> {
    let mut names: Vec<String> = TemplateFiles::iter()
        .filter_map(|path| path.strip_suffix("/package.json").map(str::to_owned))
        .filter(|name| !name.contains('/'))
        .collect();
    names.sort();
    names
}

/// Gives each template in the binary, with the description from its `package.json`.
pub fn list() -> Result<Vec<TemplateInfo>, NewProjectError> {
    template_names()
        .into_iter()
        .map(|name| {
            let package = read_package_json(&name)?;
            let description = package["description"]
                .as_str()
                .ok_or_else(|| {
                    invalid_template(&name, "package.json has no description".to_owned())
                })?
                .to_owned();
            Ok(TemplateInfo { name, description })
        })
        .collect()
}

/// Makes a project in `target` from a template. It writes nothing if `target` is not empty,
/// and it never replaces a file.
pub fn create(target: &Path, template: &str) -> Result<(), NewProjectError> {
    let available = template_names();
    if !available.iter().any(|name| name == template) {
        return Err(NewProjectError::UnknownTemplate {
            name: template.to_owned(),
            available,
        });
    }
    let folder = resolved_folder(target)?;
    let project_name = folder
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| NewProjectError::MissingName(target.to_path_buf()))?;
    let npm_name = package_name(project_name).map_err(|reason| NewProjectError::InvalidName {
        name: project_name.to_owned(),
        reason,
    })?;
    if !is_empty_or_missing(target)? {
        return Err(NewProjectError::TargetNotEmpty(target.to_path_buf()));
    }

    // Check the template metadata before the first write so a metadata error leaves no files.
    let prefix = format!("{template}/");
    let mut files = Vec::new();
    for path in TemplateFiles::iter() {
        let Some(relative) = path.strip_prefix(&prefix) else {
            continue;
        };
        let content = match relative {
            "phi.toml" => set_project_name(template, project_name)?,
            "package.json" => set_package_name(template, &npm_name)?,
            _ => embedded(&path).into_owned(),
        };
        files.push((target.join(relative), content));
    }
    for (path, content) in files {
        write_new_file(&path, &content)?;
    }
    let project = ProjectSources::read(target).map_err(NewProjectError::NamesFile)?;
    if let Some(text) = project
        .names_text(target)
        .map_err(NewProjectError::NamesFile)?
    {
        write_new_file(&target.join(NAMES_FILE), text.as_bytes())?;
    }
    Ok(())
}

/// Gives the full path of the target, so that `.` and `..` give the name of a real folder.
fn resolved_folder(target: &Path) -> Result<PathBuf, NewProjectError> {
    let io_error = |source| NewProjectError::Io {
        path: target.to_path_buf(),
        source,
    };
    if target.exists() {
        fs::canonicalize(target).map_err(io_error)
    } else {
        std::path::absolute(target).map_err(io_error)
    }
}

fn is_empty_or_missing(target: &Path) -> Result<bool, NewProjectError> {
    if target.exists() && !target.is_dir() {
        return Ok(false);
    }
    match fs::read_dir(target) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(source) => Err(NewProjectError::Io {
            path: target.to_path_buf(),
            source,
        }),
    }
}

fn embedded(path: &str) -> std::borrow::Cow<'static, [u8]> {
    TemplateFiles::get(path)
        .unwrap_or_else(|| unreachable!("{path} came from the embedded file list"))
        .data
}

fn template_text(template: &str, file: &str) -> Result<String, NewProjectError> {
    let path = format!("{template}/{file}");
    let bytes = TemplateFiles::get(&path)
        .ok_or_else(|| invalid_template(template, format!("it has no {file}")))?
        .data;
    String::from_utf8(bytes.into_owned())
        .map_err(|_| invalid_template(template, format!("{file} is not UTF-8 text")))
}

fn read_package_json(template: &str) -> Result<Value, NewProjectError> {
    parse_package_json(template, &template_text(template, "package.json")?)
}

fn parse_package_json(template: &str, text: &str) -> Result<Value, NewProjectError> {
    parse_json_file(text.as_bytes())
        .map_err(|err| invalid_template(template, format!("package.json: {err}")))
}

/// Changes only `project.name`, so the comments and the order of `phi.toml` stay.
fn set_project_name(template: &str, project_name: &str) -> Result<Vec<u8>, NewProjectError> {
    let mut manifest: toml_edit::DocumentMut = template_text(template, "phi.toml")?
        .parse()
        .map_err(|err| invalid_template(template, format!("phi.toml: {err}")))?;
    let name = manifest
        .get_mut("project")
        .and_then(|project| project.get_mut("name"))
        .and_then(toml_edit::Item::as_value_mut)
        .ok_or_else(|| invalid_template(template, "phi.toml has no project.name".to_owned()))?;
    // A new value has no decor, so the comments and spaces around the old value would be lost.
    let decor = name.decor().clone();
    *name = toml_edit::Value::from(project_name);
    *name.decor_mut() = decor;
    Ok(manifest.to_string().into_bytes())
}

fn set_package_name(template: &str, npm_name: &str) -> Result<Vec<u8>, NewProjectError> {
    let mut package = read_package_json(template)?;
    let fields = package
        .as_object_mut()
        .ok_or_else(|| invalid_template(template, "package.json is not an object".to_owned()))?;
    fields.insert("name".to_owned(), Value::String(npm_name.to_owned()));
    let mut text = serde_json::to_string_pretty(&package)
        .map_err(|err| invalid_template(template, format!("package.json: {err}")))?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// Opens the file with `create_new`, so a file that appears during the copy gives an error and
/// is not replaced.
fn write_new_file(path: &Path, content: &[u8]) -> Result<(), NewProjectError> {
    let io_error = |source| NewProjectError::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io_error)?;
    file.write_all(content).map_err(io_error)
}

fn invalid_template(template: &str, reason: String) -> NewProjectError {
    NewProjectError::InvalidTemplate {
        template: template.to_owned(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::{list, parse_package_json, template_names, TemplateFiles, DEFAULT_TEMPLATE};

    #[test]
    fn the_default_template_is_in_the_binary() {
        let templates = list().expect("valid templates");
        assert!(templates.iter().any(|info| info.name == DEFAULT_TEMPLATE));
    }

    #[test]
    fn a_package_json_refuses_a_key_two_times_with_its_json_path() {
        let error = parse_package_json("2d", "{\"name\": \"a\",\n \"name\": \"b\"}")
            .expect_err("a key two times is an error")
            .to_string();
        assert!(
            error.contains(
                "package.json: name: the object has the key \"name\" two times at line 2"
            ),
            "{error}"
        );
    }

    #[test]
    fn the_binary_has_no_generated_names_files() {
        for template in template_names() {
            let path = format!("{template}/{}", phi_engine::NAMES_FILE);
            assert!(TemplateFiles::get(&path).is_none(), "{path} is embedded");
        }
    }

    /// `phi build --web` stops without `screenshot.webp`, so a new project needs one from its
    /// template. The simple lossy format (one `VP8 ` chunk) keeps the first download small.
    #[test]
    fn each_template_has_a_simple_lossy_webp_start_screenshot() {
        for template in template_names() {
            let path = format!("{template}/screenshot.webp");
            let picture = TemplateFiles::get(&path)
                .unwrap_or_else(|| panic!("the {template} template has no screenshot.webp"))
                .data;
            assert!(
                picture.len() > 16 && &picture[..4] == b"RIFF" && &picture[8..12] == b"WEBP",
                "{path} is not a WebP file"
            );
            assert_eq!(
                &picture[12..16],
                b"VP8 ",
                "{path} is not a simple lossy WebP (VP8 chunk)"
            );
        }
    }
}
