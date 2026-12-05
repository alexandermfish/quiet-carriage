//! Startup-only, deliberately bounded subset of the production manifest contract.
use super::{Country, LandPlacement, MiddleLayer, Picture, decode_checked, registered_picture};
use crate::ui::composition::{
    Layer, MAX_MIDDLE_LAYERS, MAX_MIDDLE_QUADS, Mode, Placement, SeamCover,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Deserialize)]
struct Packet {
    schema: u32,
    bindings: Bindings,
    assets: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bindings {
    far: String,
    middle: MiddleBinding,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MiddleBinding {
    One(String),
    Many(Vec<String>),
}
impl MiddleBinding {
    fn ids(&self) -> Vec<&str> {
        match self {
            Self::One(id) => vec![id],
            Self::Many(ids) => ids.iter().map(String::as_str).collect(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthoredPlacement {
    id: String,
    x: f64,
    top_relative_to_rail: f32,
    scale: f32,
    #[serde(default)]
    occludes: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeamRecipe {
    of: String,
    seed: u64,
    variants: u32,
    variant: u32,
    density: f32,
}
struct BoundExport {
    picture: Picture,
    registration: LandPlacement,
    mode: Mode,
    occlusions: Vec<String>,
    seam_of: Option<String>,
}

#[derive(Deserialize)]
struct Export {
    state: String,
    layer: String,
    usage: String,
    revision: String,
    runtime: Vec<String>,
    dimensions: [u32; 2],
    sha256: String,
    source_scale: f32,
    top_relative_to_rail: f32,
    travel_factor: f64,
    mirror: bool,
    #[serde(default)]
    edge_overlap_fraction: f64,
    #[serde(default)]
    companions: Vec<String>,
    #[serde(default)]
    placements: Vec<AuthoredPlacement>,
    review: Option<Review>,
    loop_step: Option<f32>,
    #[serde(default)]
    alternate_overlap: bool,
    seam_cover: Option<SeamRecipe>,
}

#[derive(Deserialize)]
struct Review {
    level: String,
    revision: Option<String>,
    sha256: Option<String>,
    by: Option<String>,
    note: Option<String>,
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn resolve(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
    {
        return Err("asset paths must be repository-relative without traversal".into());
    }
    let path = root
        .join(relative)
        .canonicalize()
        .map_err(|e| format!("{}: {e}", relative.display()))?;
    let local = path
        .strip_prefix(root)
        .map_err(|_| "asset path escapes repository")?;
    if local.components().any(|part| {
        [".git", ".agents", ".codex", ".aws"]
            .iter()
            .any(|name| part.as_os_str() == *name)
    }) {
        return Err("asset path enters a protected directory".into());
    }
    Ok(path)
}

fn read(root: &Path, path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let path = resolve(root, path)?;
    let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err("asset file exceeds bounded input size or is not a file".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}

fn export(root: &Path, packet: &Packet, id: &str, layer: &str) -> Result<BoundExport, String> {
    if !identifier(id) {
        return Err(format!("invalid bound asset ID {id:?}"));
    }
    let value = packet
        .assets
        .get(id)
        .ok_or_else(|| format!("missing bound asset {id}"))?;
    let asset: Export = value.clone().try_into().map_err(|e| format!("{id}: {e}"))?;
    if !matches!(asset.state.as_str(), "draft" | "ready")
        || asset.layer != layer
        || !(asset.usage == "loop"
            || (layer == "middle"
                && matches!(asset.usage.as_str(), "placed" | "layered" | "seam-cover")))
        || asset.revision.trim().is_empty()
    {
        return Err(format!(
            "{id}: binding requires a revisioned draft/ready {layer} loop export or authored middle export"
        ));
    }
    if asset.mirror || asset.edge_overlap_fraction != 0.0 || !asset.companions.is_empty() {
        return Err(format!(
            "{id}: this binding supports unmirrored exports without fades or companions"
        ));
    }
    if (asset.loop_step.is_some() || asset.alternate_overlap)
        && (layer != "middle" || asset.usage != "loop")
    {
        return Err(format!("{id}: geometric overlap requires a middle loop"));
    }
    if asset.alternate_overlap && asset.loop_step.is_none() {
        return Err(format!("{id}: alternate overlap requires loop_step"));
    }
    let mut occlusions = Vec::new();
    let mut seam_of = None;
    let mode = if asset.usage == "seam-cover" {
        let recipe = asset
            .seam_cover
            .as_ref()
            .ok_or_else(|| format!("{id}: seam-cover requires recipe"))?;
        if !asset.placements.is_empty() {
            return Err(format!(
                "{id}: seam cover cannot also carry finite placements"
            ));
        }
        seam_of = Some(recipe.of.clone());
        Mode::SeamCover(SeamCover {
            step: 0.0,
            seed: recipe.seed,
            variants: recipe.variants,
            variant: recipe.variant,
            density: recipe.density,
        })
    } else {
        if asset.seam_cover.is_some() {
            return Err(format!("{id}: seam recipe requires seam-cover usage"));
        }
        if asset.usage == "loop" {
            if !asset.placements.is_empty() {
                return Err(format!("{id}: loop cannot carry finite placements"));
            }
            asset.loop_step.map_or(Mode::Loop, |step| Mode::Overlap {
                step,
                alternating: asset.alternate_overlap,
            })
        } else {
            let mut placements = Vec::new();
            for p in &asset.placements {
                if !identifier(&p.id) {
                    return Err(format!("{id}: invalid placement ID"));
                }
                occlusions.extend(p.occludes.iter().cloned());
                placements.push(Placement {
                    id: p.id.clone(),
                    x: p.x,
                    top: p.top_relative_to_rail,
                    scale: p.scale,
                });
            }
            Mode::Finite(placements)
        }
    };
    let width = asset.dimensions[0] as f32 * asset.source_scale;
    let height = asset.dimensions[1] as f32 * asset.source_scale;
    if !asset.source_scale.is_finite()
        || asset.source_scale <= 0.0
        || !(if asset.usage == "seam-cover" {
            64.0
        } else {
            256.0
        }..=16384.0)
            .contains(&width)
        || !(1.0..=6144.0).contains(&height)
        || !asset.top_relative_to_rail.is_finite()
        || asset.top_relative_to_rail.abs() > 6144.0
        || !asset.travel_factor.is_finite()
        || !(0.0..=112.0).contains(&asset.travel_factor)
    {
        return Err(format!(
            "{id}: unsupported or nonfinite registration/scale/travel"
        ));
    }
    if asset.runtime.len() != 1 {
        return Err(format!("{id}: expected exactly one PNG"));
    }
    let bytes = read(root, Path::new(&asset.runtime[0]), 24 * 1024 * 1024)?;
    let digest: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if asset.sha256 != digest {
        return Err(format!("{id}: PNG sha256 mismatch"));
    }
    let reviewed = if let Some(review) = &asset.review {
        match review.level.as_str() {
            "pending" => false,
            "study" | "scene" => {
                if review.revision.as_deref() != Some(&asset.revision)
                    || review.sha256.as_deref() != Some(&digest)
                    || review.by.as_deref() != Some("owner")
                    || review
                        .note
                        .as_ref()
                        .is_none_or(|note| note.trim().is_empty())
                {
                    return Err(format!("{id}: stale or invalid owner review"));
                }
                review.level == "scene"
            }
            _ => return Err(format!("{id}: unknown review level")),
        }
    } else {
        false
    };
    if asset.state == "ready" && !reviewed {
        return Err(format!("{id}: ready requires exact owner scene review"));
    }
    let (width, height, pixels) = decode_checked(&bytes, true).map_err(|e| format!("{id}: {e}"))?;
    if [width, height] != asset.dimensions {
        return Err(format!("{id}: PNG dimensions mismatch"));
    }
    Ok(BoundExport {
        picture: registered_picture(width, height, pixels),
        registration: LandPlacement {
            scale: asset.source_scale,
            top: asset.top_relative_to_rail,
            travel: asset.travel_factor,
        },
        mode,
        occlusions,
        seam_of,
    })
}

pub(super) fn load(root: &Path, manifest: &Path) -> Result<Country, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let bytes = read(&root, manifest, 1024 * 1024)?;
    let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    let packet: Packet = toml::from_str(text).map_err(|e| format!("asset manifest: {e}"))?;
    let ids = packet.bindings.middle.ids();
    if packet.schema != 1 || ids.is_empty() || ids.len() > MAX_MIDDLE_LAYERS {
        return Err("asset manifest requires schema 1 and 1–8 middle bindings".into());
    }
    let BoundExport {
        picture: hills,
        registration: far,
        ..
    } = export(&root, &packet, &packet.bindings.far, "far")?;
    let mut seen = std::collections::BTreeSet::from([packet.bindings.far.as_str()]);
    let mut middle: Vec<MiddleLayer> = Vec::new();
    let mut cover_groups: BTreeMap<String, (u64, u32, f32, std::collections::BTreeSet<u32>)> =
        BTreeMap::new();
    let mut quads = 0;
    let mut pixels = 0_u64;
    for id in ids {
        if seen.contains(id) {
            return Err("duplicate far/middle binding".into());
        }
        let BoundExport {
            picture,
            registration,
            mut mode,
            occlusions,
            seam_of,
        } = export(&root, &packet, id, "middle")?;
        if let (Mode::SeamCover(cover), Some(of)) = (&mut mode, seam_of.as_ref()) {
            let base = middle
                .iter()
                .find(|layer| layer.id == *of)
                .ok_or_else(|| format!("{id}: seam target must be an earlier middle loop"))?;
            cover.step = match base.layer.mode {
                Mode::Loop => base.layer.width.round(),
                Mode::Overlap { step, .. } => step,
                _ => return Err(format!("{id}: seam target must be a loop")),
            };
            if registration.travel != base.layer.travel {
                return Err(format!("{id}: seam cover must share target travel"));
            }
        }
        if occlusions
            .iter()
            .any(|target| !seen.contains(target.as_str()))
        {
            return Err(format!(
                "{id}: occlusion must reference an earlier bound layer"
            ));
        }
        let layer = Layer {
            width: picture.width as f32 * registration.scale,
            height: picture.height as f32 * registration.scale,
            top: registration.top,
            travel: registration.travel,
            mode,
        };
        layer.validate().map_err(|e| format!("{id}: {e}"))?;
        if let (Mode::SeamCover(cover), Some(of)) = (&layer.mode, seam_of) {
            let group = cover_groups.entry(of).or_insert_with(|| {
                (
                    cover.seed,
                    cover.variants,
                    cover.density,
                    std::collections::BTreeSet::new(),
                )
            });
            if (group.0, group.1, group.2) != (cover.seed, cover.variants, cover.density)
                || !group.3.insert(cover.variant)
            {
                return Err(format!(
                    "{id}: incompatible or duplicate seam-cover variants"
                ));
            }
        }
        quads += layer.maximum_quads();
        pixels += u64::from(picture.width) * u64::from(picture.height);
        if quads > MAX_MIDDLE_QUADS || pixels > 8_388_608 {
            return Err("middle composition exceeds quad/pixel budget".into());
        }
        seen.insert(id);
        middle.push(MiddleLayer {
            id: id.into(),
            picture,
            layer,
        });
    }
    if cover_groups
        .values()
        .any(|(_, variants, _, ids)| ids.len() != *variants as usize)
    {
        return Err("seam-cover group must bind every declared variant".into());
    }
    Ok(Country { hills, far, middle })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::art::Artwork;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        root: PathBuf,
        text: String,
    }

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "quiet-carriage-binding-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).unwrap();
            let mut bytes = Vec::new();
            {
                let mut encoder = png::Encoder::new(&mut bytes, 32, 16);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header().unwrap();
                writer
                    .write_image_data(&[20, 80, 40, 255].repeat(32 * 16))
                    .unwrap();
            }
            fs::write(root.join("layer.png"), &bytes).unwrap();
            fs::write(root.join("brief.md"), "Diagnostic fixture, not artwork").unwrap();
            let digest: String = Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            let mut text = "schema=1\nowner=\"fixture\"\nstatus=\"draft\"\ngeneration_brief=\"brief.md\"\n[bindings]\nfar=\"alternate-far\"\nmiddle=\"alternate-middle\"\n".to_owned();
            for (id, layer) in [("alternate-far", "far"), ("alternate-middle", "middle")] {
                text.push_str(&format!(
                    r#"
[assets.{id}]
state="draft"
layer="{layer}"
usage="loop"
revision="fixture-r1"
runtime=["layer.png"]
dimensions=[32,16]
sha256="{digest}"
source_scale=32.0
top_relative_to_rail=-400.0
travel_factor=2.0
mirror=false
"#
                ));
            }
            let fixture = Self { root, text };
            fixture.save(&fixture.text);
            fixture
        }

        fn save(&self, text: &str) {
            fs::write(self.root.join("assets.toml"), text).unwrap();
        }
        fn load(&self) -> Result<Country, String> {
            load(&self.root, Path::new("assets.toml"))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn alternate_roles_decode_once_and_drive_registered_layout() {
        let fixture = Fixture::new();
        let art = Artwork::load_selected(&fixture.root, Some(Path::new("assets.toml"))).unwrap();
        assert_eq!((art.hills.width, art.fields.height), (32, 16));
        assert_eq!(art.hills.pixels[0..4], [20, 80, 40, 255]);
        assert!(std::sync::Arc::ptr_eq(
            &art.hills.pixels,
            &art.clone().hills.pixels
        ));
        fs::remove_file(fixture.root.join("layer.png")).unwrap();
        let layout = |distance| {
            crate::ui::scenery::layout(
                &art,
                distance,
                crate::scene::LondonDeparture::at_preview_distance(distance),
                iced::Size::new(1120.0, 720.0),
                crate::environment::Weather::default(),
                0.0,
            )
        };
        let a = layout(100.0);
        let b = layout(110.0);
        let far =
            |quads: &[crate::ui::scenery::Quad]| quads.iter().find(|q| q.kind == 9).unwrap().rect;
        assert!(
            (far(&a).width - 1024.0 * super::super::super::composition::BACKGROUND_SCALE).abs()
                < 1.0
        );
        assert!((far(&a).height - 512.0 * 0.92).abs() < 1.0);
        assert_eq!(far(&a).y, (720.0_f32 * 0.80 - 400.0 * 0.92).floor());
        assert!((far(&a).x - far(&b).x - 20.0 * 0.8 * 0.92).abs() < 1.0);
    }

    fn authored_fixture() -> Fixture {
        let mut fixture = Fixture::new();
        let middle = fixture
            .text
            .split("[assets.alternate-middle]")
            .nth(1)
            .unwrap()
            .to_owned();
        fixture.text = fixture
            .text
            .split("[assets.alternate-middle]")
            .next()
            .unwrap()
            .replace(
                "middle=\"alternate-middle\"",
                "middle=[\"piece-a\",\"piece-b\",\"piece-c\"]",
            );
        for (i, id) in ["piece-a", "piece-b", "piece-c"].into_iter().enumerate() {
            let mut bytes = Vec::new();
            {
                let mut encoder = png::Encoder::new(&mut bytes, 32, 16);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header().unwrap();
                let mut pixels = vec![0; 32 * 16 * 4];
                for (n, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    p.copy_from_slice(&[
                        30 + i as u8 * 50,
                        100,
                        60,
                        if n % 32 < 8 { 0 } else { 255 },
                    ]);
                }
                writer.write_image_data(&pixels).unwrap();
            }
            let digest: String = Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            fs::write(fixture.root.join(format!("{id}.png")), &bytes).unwrap();
            let old_hash = middle.lines().find(|s| s.starts_with("sha256=")).unwrap();
            let body = middle
                .replace("usage=\"loop\"", "usage=\"layered\"")
                .replace("layer.png", &format!("{id}.png"))
                .replace(old_hash, &format!("sha256=\"{digest}\""));
            fixture.text.push_str(&format!("[assets.{id}]\n{body}\n[[assets.{id}.placements]]\nid=\"{id}-site\"\nx={}\ntop_relative_to_rail=-400.0\nscale=1.0\noccludes=[\"alternate-far\"]\n",-500+i as i32*300));
        }
        fixture.save(&fixture.text);
        fixture
    }

    #[test]
    fn distinct_transparent_exports_reach_renderer_in_authored_order_without_wrapping() {
        let fixture = authored_fixture();
        let art = Artwork::load_selected(&fixture.root, Some(Path::new("assets.toml"))).unwrap();
        assert_eq!(art.middle.len(), 3);
        assert!(std::sync::Arc::ptr_eq(
            &art.fields.pixels,
            &art.middle[0].picture.pixels
        ));
        for (i, layer) in art.middle.iter().enumerate() {
            assert_eq!(layer.picture.pixels[0], 30 + i as u8 * 50);
            assert_eq!(layer.picture.pixels[3], 0);
            assert_eq!(layer.picture.pixels[8 * 4 + 3], 255);
            fs::remove_file(fixture.root.join(format!("{}.png", layer.id))).unwrap();
        }
        let layout = |distance, width, height| {
            crate::ui::scenery::layout(
                &art,
                distance,
                crate::scene::LondonDeparture::at_preview_distance(distance),
                iced::Size::new(width, height),
                crate::environment::Weather::default(),
                0.0,
            )
        };
        let a = layout(100.0, 1120.0, 720.0);
        let pieces: Vec<_> = a.iter().filter(|q| q.kind == 10).collect();
        assert_eq!(
            pieces.iter().map(|q| q.image).collect::<Vec<_>>(),
            vec![9, 10, 11]
        );
        assert!(
            pieces
                .windows(2)
                .all(|p| p[0].rect.x + p[0].rect.width > p[1].rect.x)
        );
        assert!(
            pieces
                .iter()
                .all(|q| !q.mirrored && q.opacity == 1.0 && q.uv == [0.0, 0.0, 1.0, 1.0])
        );
        let b = layout(110.0, 1120.0, 720.0);
        assert!(
            (pieces[0].rect.x
                - b.iter().find(|q| q.kind == 10).unwrap().rect.x
                - 20.0 * 0.8 * 0.92)
                .abs()
                < 1.0
        );
        let repeated = layout(100.0, 1120.0, 720.0);
        assert_eq!(
            pieces[0].rect,
            repeated.iter().find(|q| q.kind == 10).unwrap().rect
        );
        let wide = layout(100.0, 2560.0, 1440.0);
        let first = wide.iter().find(|q| q.kind == 10).unwrap();
        assert_eq!(pieces[0].rect.x - 560.0, first.rect.x - 1280.0);
        assert_eq!(pieces[0].rect.size(), first.rect.size());
        assert!(
            !layout(1_000_000.0, 1120.0, 720.0)
                .iter()
                .any(|q| q.kind == 10)
        );
    }

    #[test]
    fn geometric_overlap_and_seeded_covers_bind_to_the_same_world_seam() {
        let fixture = authored_fixture();
        let mut text = fixture
            .text
            .split("[assets.piece-a]")
            .next()
            .unwrap()
            .to_owned();
        for (i, id) in ["piece-a", "piece-b", "piece-c"].into_iter().enumerate() {
            let marker = format!("[assets.{id}]");
            let body = fixture
                .text
                .split(&marker)
                .nth(1)
                .unwrap()
                .split("[[assets.")
                .next()
                .unwrap();
            let body = body.replace(
                "usage=\"layered\"",
                if i == 0 {
                    "usage=\"loop\"\nloop_step=768.0\nalternate_overlap=true"
                } else {
                    "usage=\"seam-cover\""
                },
            );
            text.push_str(&format!("{marker}\n{body}"));
            if i > 0 {
                text.push_str(&format!("[assets.{id}.seam_cover]\nof=\"piece-a\"\nseed=97\nvariants=2\nvariant={}\ndensity=1.0\n",i-1));
            }
        }
        fixture.save(&text);
        let art = Artwork::load_selected(&fixture.root, Some(Path::new("assets.toml"))).unwrap();
        assert!(matches!(art.middle[0].layer.mode, Mode::Overlap { .. }));
        assert_eq!(art.middle[1].layer.travel, art.middle[0].layer.travel);
        for distance in [100.0, 110.0, 1000.0] {
            let quads = crate::ui::scenery::layout(
                &art,
                distance,
                crate::scene::LondonDeparture::at_preview_distance(distance),
                iced::Size::new(4096.0, 1440.0),
                crate::environment::Weather::default(),
                0.0,
            );
            assert!(quads.len() <= 128);
            let pieces: Vec<_> = quads
                .iter()
                .filter(|q| q.image == 10 || q.image == 11)
                .collect();
            assert!(!pieces.is_empty());
            for piece in pieces {
                let centre = (f64::from(piece.rect.x + piece.rect.width * 0.5) - 2048.0) / 0.92
                    + distance * 2.0 * 0.8;
                assert!((centre - (centre / 768.0).round() * 768.0).abs() < 2.0);
                assert!(!piece.mirrored);
            }
        }
        for (old, new, fragment) in [
            ("loop_step=768.0", "loop_step=500.0", "overlap step"),
            ("of=\"piece-a\"", "of=\"piece-c\"", "earlier middle loop"),
            ("variant=1", "variant=0", "duplicate seam"),
            ("variants=2", "variants=3", "every declared variant"),
            ("density=1.0", "density=nan", "density"),
        ] {
            fixture.save(&text.replace(old, new));
            let error = fixture.load().err().expect("bad composition must fail");
            assert!(error.contains(fragment), "{error}");
        }
        fixture.save(&text.replacen("travel_factor=2.0", "travel_factor=3.0", 2));
        assert!(
            fixture
                .load()
                .err()
                .unwrap()
                .contains("share target travel")
        );
    }

    #[test]
    fn authored_binding_rejects_ambiguous_order_bad_geometry_and_excess_budget() {
        let fixture = authored_fixture();
        for (old, new, fragment) in [
            (
                "middle=[\"piece-a\",\"piece-b\",\"piece-c\"]",
                "middle=[\"piece-a\",\"piece-a\"]",
                "duplicate",
            ),
            (
                "occludes=[\"alternate-far\"]",
                "occludes=[\"piece-c\"]",
                "earlier bound",
            ),
            ("scale=1.0", "scale=nan", "placement"),
            ("x=-500", "x=inf", "placement"),
            ("id=\"piece-a-site\"", "id=\"Bad_ID\"", "placement ID"),
            ("scale=1.0", "scale=1.0\nunknown=0", "unknown field"),
        ] {
            fixture.save(&fixture.text.replace(old, new));
            let error = fixture.load().err().expect("invalid composition must fail");
            assert!(error.contains(fragment), "{error}");
        }
        // Eight minimum-width support loops exceed the 64-quad middle allocation.
        let mut text = fixture
            .text
            .split("[assets.piece-a]")
            .next()
            .unwrap()
            .to_owned();
        let ids: Vec<_> = (0..8).map(|n| format!("budget-{n}")).collect();
        text = text.replace(
            "middle=[\"piece-a\",\"piece-b\",\"piece-c\"]",
            &format!("middle={ids:?}"),
        );
        let base = Fixture::new();
        let body = base
            .text
            .split("[assets.alternate-middle]")
            .nth(1)
            .unwrap()
            .replace("source_scale=32.0", "source_scale=8.0");
        for id in ids {
            text.push_str(&format!("[assets.{id}]\n{body}"));
        }
        fixture.save(&text);
        assert!(fixture.load().err().unwrap().contains("budget"));
    }

    #[test]
    fn default_absence_uses_embedded_but_explicit_or_present_bad_input_fails() {
        let fixture = Fixture::new();
        let art = Artwork::load_selected(&fixture.root, None).unwrap();
        assert_eq!(art.hills.width, 1881);
        assert!(Artwork::load_selected(&fixture.root, Some(Path::new("missing.toml"))).is_err());
        let default = fixture
            .root
            .join("assets/art/scenery/london-country/production/assets.toml");
        fs::create_dir_all(default.parent().unwrap()).unwrap();
        fs::write(default, "invalid TOML").unwrap();
        assert!(Artwork::load_selected(&fixture.root, None).is_err());
    }

    #[test]
    fn bad_roles_hash_geometry_review_and_unsupported_composition_fail() {
        let fixture = Fixture::new();
        for (old, new, message) in [
            ("far=\"alternate-far\"", "far=\"missing\"", "missing bound"),
            (
                "dimensions=[32,16]",
                "dimensions=[33,16]",
                "dimensions mismatch",
            ),
            (
                "runtime=[\"layer.png\"]",
                "runtime=[\"../layer.png\"]",
                "traversal",
            ),
            ("source_scale=32.0", "source_scale=nan", "registration"),
            ("mirror=false", "mirror=true", "unmirrored"),
            (
                "usage=\"loop\"",
                "usage=\"layered\"",
                "loop export or authored middle export",
            ),
            (
                "mirror=false",
                "mirror=false\nedge_overlap_fraction=0.12",
                "without fades",
            ),
            ("state=\"draft\"", "state=\"ready\"", "owner scene review"),
        ] {
            fixture.save(&fixture.text.replace(old, new));
            let error = fixture.load().err().expect("invalid fixture must fail");
            assert!(error.contains(message), "{error}");
        }
        fixture.save(&fixture.text);
        fs::write(fixture.root.join("layer.png"), "changed bytes").unwrap();
        assert!(fixture.load().err().unwrap().contains("sha256 mismatch"));
    }

    #[test]
    fn current_packet_matches_embedded_registration_without_approval() {
        let country = load(
            Path::new(env!("CARGO_MANIFEST_DIR")),
            Path::new("assets/art/scenery/london-country/production/assets.toml"),
        )
        .unwrap();
        assert_eq!(country.hills.width, 1881);
        assert_eq!(country.far.top, -627.0);
        assert_eq!(country.middle[0].layer.travel, 3.5);
    }
}
