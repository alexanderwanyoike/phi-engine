use phi_engine::{render::RenderPreference, ProjectManifest};

use super::controls::{controls, Control};
use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;

const PAGE: &str = include_str!("../../web/index.html");
const SCRIPT: &str = include_str!("../../web/loader.js");
const RENDER_LEVEL: &str = include_str!("../../web/render-level.js");
const STYLE: &str = include_str!("../../web/loader.css");

/// Writes the loader page with the name and the controls of the game, and its script and style.
pub fn write_loader_page(
    out: &OutputFolder,
    manifest: &ProjectManifest,
) -> Result<(), WebBuildError> {
    out.write("index.html", page(manifest))?;
    out.write("loader.js", SCRIPT)?;
    out.write("render-level.js", RENDER_LEVEL)?;
    out.write("loader.css", STYLE)
}

fn page(manifest: &ProjectManifest) -> String {
    let rows: String = controls(&manifest.input).iter().map(row).collect();
    let render_level = match manifest.render.level {
        RenderPreference::Auto => "auto",
        RenderPreference::Full => "full",
        RenderPreference::Standard => "standard",
        RenderPreference::Basic => "basic",
    };
    PAGE.replace("{{name}}", &escape(&manifest.project.name))
        .replace("{{controls}}", &rows)
        .replace("{{render_level}}", render_level)
}

fn row(control: &Control) -> String {
    format!(
        "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td></tr>",
        escape(&control.name),
        inputs(&control.keyboard_and_mouse),
        inputs(&control.gamepad),
    )
}

fn inputs(names: &[&str]) -> String {
    if names.is_empty() {
        "None".to_owned()
    } else {
        escape(&names.join(", "))
    }
}

/// Text for an HTML element or attribute. A brace is also escaped, so that text from
/// phi.toml cannot make a placeholder of the page.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            '{' => escaped.push_str("&#123;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{escape, page};
    use phi_engine::ProjectManifest;

    #[test]
    fn the_loader_page_carries_the_parsed_project_render_level() {
        let manifest: ProjectManifest = toml::from_str(
            r#"
            [project]
            name = "Test"
            entry_scene = "main"
            [render]
            level = 'basic'
            "#,
        )
        .unwrap();
        assert!(page(&manifest).contains(r#"data-render-level="basic""#));
    }

    #[test]
    fn the_text_of_phi_toml_cannot_add_html_or_a_placeholder() {
        assert_eq!(
            escape(r#"<a href="x">Tom & 'Jo'</a> {{controls}}"#),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jo&#39;&lt;/a&gt; &#123;&#123;controls}}"
        );
    }
}
