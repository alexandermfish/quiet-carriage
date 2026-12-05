//! Opt-in composition diagnostic, separate from production art manifests.
use super::{Picture, decode_checked, registered_picture};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Component, Path};

#[derive(Clone, Debug)]
pub struct Study {
    pub camera_origin: f64,
    pub scale: f32,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub picture: Picture,
    pub rect: [f32; 4],
    pub travel: f64,
    pub padding: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    label: String,
    master: String,
    master_sha256: String,
    camera_origin: f64,
    scale: f32,
    layers: Vec<Binding>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    id: String,
    path: String,
    sha256: String,
    x: f32,
    y: f32,
    width: u32,
    height: u32,
    travel: f64,
    padding: u32,
}

fn read(root: &Path, path: &Path) -> Result<Vec<u8>, String> {
    if path.is_absolute()
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("study paths must be repository-relative".into());
    }
    let path = root.join(path).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(root.canonicalize().map_err(|e| e.to_string())?) {
        return Err("study path escapes repository".into());
    }
    if path.metadata().map_err(|e| e.to_string())?.len() > 32 * 1024 * 1024 {
        return Err("study file exceeds 32 MiB".into());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

fn checked(root: &Path, path: &str, hash: &str) -> Result<Vec<u8>, String> {
    let bytes = read(root, Path::new(path))?;
    let actual: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual != hash {
        return Err(format!("stale study source/export: {path}"));
    }
    Ok(bytes)
}

impl Study {
    pub fn load(root: &Path, path: &Path) -> Result<Self, String> {
        let manifest: Manifest =
            serde_json::from_slice(&read(root, path)?).map_err(|e| e.to_string())?;
        if manifest.schema != 1
            || !manifest.label.starts_with("COMPOSITION BLOCKOUT")
            || manifest.layers.is_empty()
            || manifest.layers.len() > 16
            || !manifest.camera_origin.is_finite()
            || manifest.camera_origin.abs() > 100_000.0
            || !(0.25..=1.0).contains(&manifest.scale)
        {
            return Err("invalid composition study bounds/label".into());
        }
        checked(root, &manifest.master, &manifest.master_sha256)?;
        let mut layers = Vec::new();
        let mut ids = std::collections::HashSet::new();
        let mut pixels = 0_u64;
        for layer in manifest.layers {
            if !ids.insert(layer.id.clone())
                || layer.id.is_empty()
                || !layer.x.is_finite()
                || layer.x.abs() > 100_000.0
                || !layer.y.is_finite()
                || layer.y.abs() > 4096.0
                || !(0.0..=112.0).contains(&layer.travel)
                || layer.width == 0
                || layer.width > 2300
                || layer.height == 0
                || layer.height > 1536
                || layer.padding != 1
            {
                return Err("invalid study layer".into());
            }
            let bytes = checked(root, &layer.path, &layer.sha256)?;
            let (width, height, rgba) = decode_checked(&bytes, true)?;
            if width != layer.width + layer.padding * 2 || height != layer.height {
                return Err("study registration does not match export".into());
            }
            pixels += u64::from(width) * u64::from(height);
            if pixels > 32 * 1024 * 1024 {
                return Err("study exceeds 128 MiB decoded budget".into());
            }
            layers.push(Layer {
                picture: registered_picture(width, height, rgba),
                rect: [layer.x, layer.y, layer.width as f32, layer.height as f32],
                travel: layer.travel,
                padding: layer.padding,
            });
        }
        Ok(Self {
            camera_origin: manifest.camera_origin,
            scale: manifest.scale,
            layers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn study_paths_cannot_escape_the_repository() {
        for name in ["../secret", "/tmp/secret", "source/../../secret"] {
            assert!(read(Path::new(env!("CARGO_MANIFEST_DIR")), Path::new(name)).is_err());
        }
    }

    #[test]
    fn registered_master_and_padded_exports_load_together() {
        let study = Study::load(
            Path::new(env!("CARGO_MANIFEST_DIR")),
            Path::new("assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/study.json"),
        )
        .unwrap();
        assert_eq!(study.layers.len(), 12);
        assert_eq!(study.layers[0].picture.width, 2002);
        assert_eq!(study.layers[6].rect, [-2000., -600., 2000., 1100.]);
    }
}
