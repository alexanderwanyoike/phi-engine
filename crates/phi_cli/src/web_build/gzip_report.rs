use std::fmt;
use std::io::Write;

use flate2::write::GzEncoder;
use flate2::Compression;

use super::output_folder::OutputFolder;
use super::web_backend::WebBackend;
use super::web_build_error::WebBuildError;

/// The estimated gzip size of each packaged file.
pub struct GzipReport {
    sizes: Vec<(String, u64)>,
}

impl GzipReport {
    /// Measures all files, including all three engine builds.
    pub fn measure(out: &OutputFolder) -> Result<Self, WebBuildError> {
        let sizes = out
            .files()?
            .into_iter()
            .map(|path| {
                let file = out.root().join(&path);
                let bytes = std::fs::read(&file).map_err(WebBuildError::io(&file))?;
                let size = gzip_size(&bytes).map_err(WebBuildError::io(file))?;
                Ok((path, size))
            })
            .collect::<Result<_, WebBuildError>>()?;
        Ok(Self { sizes })
    }

    fn total_for(&self, backend: WebBackend) -> u64 {
        let excluded: Vec<_> = WebBackend::ALL
            .into_iter()
            .filter(|other| *other != backend)
            .flat_map(WebBackend::files)
            .collect();
        self.sizes
            .iter()
            .filter(|(path, _)| !excluded.contains(&path.as_str()))
            .map(|(_, size)| size)
            .sum()
    }
}

/// Uses the default gzip level for a repeatable estimate.
fn gzip_size(bytes: &[u8]) -> std::io::Result<u64> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?.len() as u64)
}

fn kilobytes(bytes: u64) -> String {
    format!("{:.1} kB", bytes as f64 / 1000.0)
}

impl fmt::Display for GzipReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Size of each file with gzip:")?;
        for (path, size) in &self.sizes {
            writeln!(f, "{:>12}  {path}", kilobytes(*size))?;
        }
        let assets_size = self
            .sizes
            .iter()
            .filter(|(path, _)| path.starts_with("game/assets/"))
            .map(|(_, size)| size)
            .sum();
        writeln!(f, "{:>12}  Assets total", kilobytes(assets_size))?;
        for backend in WebBackend::ALL {
            writeln!(
                f,
                "{:>12}  {} total",
                kilobytes(self.total_for(backend)),
                backend.name()
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_download_report_lists_each_level_without_the_other_engines() {
        let report = GzipReport {
            sizes: [
                ("phi_web.js", 100),
                ("phi_web_bg.wasm", 1900),
                ("full/phi_web.js", 100),
                ("full/phi_web_bg.wasm", 900),
                ("basic/phi_web.js", 100),
                ("basic/phi_web_bg.wasm", 700),
                ("files.json", 100),
                ("game/scripts.js", 400),
            ]
            .into_iter()
            .map(|(name, bytes)| (name.to_owned(), bytes))
            .collect(),
        };
        let text = report.to_string();
        assert!(
            text.lines().any(|line| line.trim() == "1.5 kB  Full total"),
            "Full must include the shared files but not Standard: {text}"
        );
        assert!(
            text.lines()
                .any(|line| line.trim() == "2.5 kB  Standard total"),
            "Standard must include the shared files but not Full or Basic: {text}"
        );
        assert!(
            text.lines()
                .any(|line| line.trim() == "1.3 kB  Basic total"),
            "Basic must include the shared files but not Standard or Full: {text}"
        );
    }
}
