//! Explicit compiled cloud exports. Candidate originals and approval stay separate.
use super::{Picture, decode_checked, registered_picture};
use crate::environment::clouds::Layout;

const SOURCES: [(&str, &[u8]); 4] = [
    (
        "fair-broken",
        include_bytes!(
            "../../../assets/art/weather/clouds/production/exports/fair-weather/r001/fair-broken.png"
        ),
    ),
    (
        "fair-tower",
        include_bytes!(
            "../../../assets/art/weather/clouds/production/exports/fair-weather/r001/fair-tower.png"
        ),
    ),
    (
        "broken-cover",
        include_bytes!(
            "../../../assets/art/weather/clouds/production/exports/fair-weather/r001/broken-cover.png"
        ),
    ),
    (
        "overcast-bank",
        include_bytes!(
            "../../../assets/art/weather/clouds/production/exports/overcast/r001/overcast-bank.png"
        ),
    ),
];

#[derive(Clone, Debug)]
pub struct Clouds {
    pub pictures: Vec<Picture>,
    pub layout: Layout,
    pub aspects: Vec<f32>,
}

impl Clouds {
    pub fn load() -> Self {
        let pictures: Vec<_> = SOURCES
            .iter()
            .map(|(_, bytes)| {
                let (w, h, pixels) =
                    decode_checked(bytes, true).expect("bounded RGBA cloud export");
                registered_picture(w, h, pixels)
            })
            .collect();
        let aspects: Vec<_> = pictures
            .iter()
            .map(|p| p.height as f32 / p.width as f32)
            .collect();
        let layout: Layout = toml::from_str(include_str!(
            "../../../assets/art/weather/clouds/production/layout.toml"
        ))
        .expect("compiled cloud layout");
        layout
            .validate(&aspects)
            .expect("validated cloud geometry and budget");
        Self {
            pictures,
            layout,
            aspects,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    #[test]
    fn overlapping_ceiling_has_painted_support_everywhere_in_its_repeat() {
        let clouds = Clouds::load();
        let pic = &clouds.pictures[clouds.layout.ceiling.asset];
        // Sample the shader's actual alpha-weighted support over a complete cell,
        // including its joins: no denominator gaps or invented black paint.
        for y in 0..=80 {
            for x in 0..=80 {
                let p = [x as f32 / 80.0, y as f32 / 80.0];
                let mut weight = 0.0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let u = (p[0] - (p[0].floor() + dx as f32 + 0.5)) / 2.4 + 0.5;
                        let v = (p[1] - (p[1].floor() + dy as f32 + 0.5)) / 4.8 + 0.55;
                        if u > 0.0 && u < 1.0 && v > 0.0 && v < 1.0 {
                            let px = (u * pic.width as f32) as usize;
                            let py = (v * pic.height as f32) as usize;
                            let a = f32::from(pic.pixels[(py * pic.width as usize + px) * 4 + 3])
                                / 255.0;
                            if a > 0.01 {
                                let fade = |d: f32| {
                                    let t = ((d.abs() - 1.0) / 0.5).clamp(0.0, 1.0);
                                    1.0 - t * t * (3.0 - 2.0 * t)
                                };
                                weight += a
                                    * a
                                    * fade(p[0] - (p[0].floor() + dx as f32 + 0.5))
                                    * fade(p[1] - (p[1].floor() + dy as f32 + 0.5));
                            }
                        }
                    }
                }
                assert!(weight > 0.10, "ceiling hole at {p:?}: {weight}");
            }
        }
    }
    #[test]
    fn exports_match_provenance_slots_and_pixel_budget() {
        let records: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/art/weather/clouds/production/assets.json"
        ))
        .unwrap();
        let art = Clouds::load();
        assert_eq!(
            art.pictures.iter().map(|p| p.pixels.len()).sum::<usize>(),
            24 * 1024 * 1024
        );
        for (slot, (id, bytes)) in SOURCES.iter().enumerate() {
            let record = &records["assets"][slot];
            assert_eq!(record["id"], *id);
            assert_eq!(record["slot"], slot);
            let hash: String = Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(record["sha256"], hash);
            assert_eq!(record["status"], "draft");
            assert!(
                art.pictures[slot]
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] == 0)
            );
        }
    }
}
