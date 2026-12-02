use std::fmt;
use std::io::Write;

use flate2::write::GzEncoder;
use flate2::Compression;

use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;

/// The size of each file of a web build with gzip, as a static host sends it.
pub struct GzipReport {
    sizes: Vec<(String, u64)>,
}

impl GzipReport {
    /// Measures all the files in the folder, because the page downloads each of them.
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

    pub fn total(&self) -> u64 {
        self.sizes.iter().map(|(_, size)| size).sum()
    }

    pub fn check_limit(&self, max_gzip_kb: u64) -> Result<(), WebBuildError> {
        if self.total() > max_gzip_kb.saturating_mul(1000) {
            Err(WebBuildError::AboveSizeLimit {
                total: kilobytes(self.total()),
                max_gzip_kb,
            })
        } else {
            Ok(())
        }
    }
}

/// Hosts often use the default level, so this level gives the size that a player downloads.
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
        write!(f, "{:>12}  Total", kilobytes(self.total()))
    }
}
