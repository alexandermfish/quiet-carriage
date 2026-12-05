//! Stable world-space painted clouds; wind and journey distance are independent.
use serde::Deserialize;

pub const MAX_CLOUDS: usize = 24;
pub const MAX_VIEWPORT: f32 = 4096.0;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Depth {
    Deep,
    MediumFar,
    Mid,
    Close,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Layer {
    pub depth: Depth,
    pub assets: Vec<usize>,
    pub camera_factor: f64,
    pub wind_factor: f64,
    pub spacing: f64,
    pub offset: f64,
    pub width: [f32; 2],
    pub top_relative_to_rail: f32,
}
/// A continuous ceiling samples overlapping copies of one painted bank. It is
/// independent of the finite parallax banks, and only fills above 65% coverage.
#[derive(Clone, Debug, Deserialize)]
pub struct Ceiling {
    pub asset: usize,
    pub camera_factor: f64,
    pub wind_factor: f64,
    pub cell: [f32; 2],
}
impl Ceiling {
    pub fn opacity(cover: f32) -> f32 {
        if !cover.is_finite() {
            return 0.0;
        }
        let t = ((cover - 0.65) / 0.35).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
    pub fn uv(&self, journey: f64, wind: f64, screen: [f32; 2]) -> [f32; 4] {
        // Reduce in f64 before GPU conversion to keep motion smooth on long rides.
        let x = (journey * self.camera_factor + wind * self.wind_factor
            - f64::from(screen[0]) * 0.5)
            / f64::from(self.cell[0]);
        let x = x.rem_euclid(4096.0) as f32;
        [
            x,
            -screen[1] * 0.8 / self.cell[1],
            x + screen[0] / self.cell[0],
            screen[1] * 0.2 / self.cell[1],
        ]
    }
}
#[derive(Clone, Debug, Deserialize)]
pub struct Layout {
    pub seed: u64,
    pub ceiling: Ceiling,
    pub layers: Vec<Layer>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    pub id: (Depth, i64),
    pub asset: usize,
    pub rect: [f32; 4],
    pub opacity: f32,
}
fn hash(mut v: u64) -> u64 {
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}
fn unit(value: u64) -> f32 {
    ((hash(value) >> 40) as f32) / 16_777_216.0
}
impl Layout {
    pub fn validate(&self, aspects: &[f32]) -> Result<(), String> {
        if self.layers.is_empty() || self.layers.len() > 4 {
            return Err("cloud layout requires 1–4 ordered depth bands".into());
        }
        if self.ceiling.asset >= aspects.len()
            || self
                .ceiling
                .cell
                .iter()
                .any(|v| !v.is_finite() || !(256.0..=2304.0).contains(v))
            || [self.ceiling.camera_factor, self.ceiling.wind_factor]
                .iter()
                .any(|v| !v.is_finite() || !(0.0..=128.0).contains(v))
        {
            return Err("invalid painted ceiling geometry".into());
        }
        let mut maximum = 1;
        for (index, layer) in self.layers.iter().enumerate() {
            if index > 0 && self.layers[index - 1].depth >= layer.depth {
                return Err("cloud depths must be unique and ordered back to front".into());
            }
            if layer.assets.is_empty()
                || layer.assets.len() > 8
                || layer
                    .assets
                    .iter()
                    .any(|&a| a >= aspects.len() || !aspects[a].is_finite() || aspects[a] <= 0.0)
                || !layer.camera_factor.is_finite()
                || !layer.wind_factor.is_finite()
                || layer.camera_factor < 0.0
                || layer.wind_factor < 0.0
                || layer.camera_factor > 128.0
                || layer.wind_factor > 128.0
                || !layer.spacing.is_finite()
                || !layer.offset.is_finite()
                || layer.offset.abs() > 1.0e9
                || layer.spacing > 1.0e9
                || !layer.top_relative_to_rail.is_finite()
                || layer.width.iter().any(|v| !v.is_finite() || *v < 1.0)
                || layer.width[1] < layer.width[0]
                || layer.width[1] > 2304.0
                || layer.spacing < f64::from(layer.width[1]) * 0.65
            {
                return Err("invalid cloud asset, geometry or motion coefficient".into());
            }
            maximum +=
                ((f64::from(MAX_VIEWPORT + layer.width[1]) / layer.spacing).ceil() as usize) + 2;
        }
        if maximum > MAX_CLOUDS {
            return Err("cloud layout exceeds the shared quad budget".into());
        }
        Ok(())
    }
    pub fn visible(
        &self,
        cover: f32,
        journey: f64,
        wind: f64,
        screen: [f32; 2],
        aspects: &[f32],
    ) -> Vec<Cloud> {
        if !journey.is_finite()
            || !wind.is_finite()
            || !cover.is_finite()
            || screen.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || screen[0] > MAX_VIEWPORT
            || cover <= 0.0
        {
            return Vec::new();
        }
        let mut result = Vec::with_capacity(MAX_CLOUDS);
        for layer in &self.layers {
            let distance = journey * layer.camera_factor + wind * layer.wind_factor;
            if !distance.is_finite() || distance.abs() > 1.0e12 {
                continue;
            }
            // Conservative cell range includes jitter and the entire painted bounds.
            let extent = f64::from(screen[0] + layer.width[1]) * 0.5;
            let first = ((distance - extent - layer.offset) / layer.spacing).floor() as i64 - 1;
            let last = ((distance + extent - layer.offset) / layer.spacing).ceil() as i64 + 1;
            for cell in first..=last {
                let key =
                    self.seed ^ (cell as u64).wrapping_mul(7919) ^ ((layer.depth as u64 + 1) * 73);
                let width = layer.width[0] + (layer.width[1] - layer.width[0]) * unit(key);
                let asset = layer.assets[(hash(key ^ 301) % layer.assets.len() as u64) as usize];
                let height = width * aspects[asset];
                let anchor = cell as f64 * layer.spacing
                    + layer.offset
                    + f64::from(unit(key ^ 91) - 0.5) * layer.spacing * 0.25;
                let x = (f64::from(screen[0]) * 0.5 + anchor - distance) as f32 - width * 0.5;
                let y = screen[1] * 0.8 + layer.top_relative_to_rail + unit(key ^ 47) * 60.0;
                // Coverage controls eligibility rather than washing out every
                // painted bank. The opening principal bank survives fair skies.
                let threshold = if layer.depth == Depth::Mid && cell == 0 {
                    0.01
                } else {
                    let base = match layer.depth {
                        Depth::Deep => 0.35,
                        Depth::MediumFar => 0.22,
                        Depth::Mid => 0.02,
                        Depth::Close => 0.42,
                    };
                    base + unit(key ^ 181) * 0.15
                };
                let opacity = ((cover.clamp(0.0, 1.0) - threshold) / 0.08).clamp(0.0, 1.0);
                if x + width > 0.0
                    && x < screen[0]
                    && y + height > 0.0
                    && y < screen[1]
                    && opacity > 0.001
                {
                    result.push(Cloud {
                        id: (layer.depth, cell),
                        asset,
                        rect: [x, y, width, height],
                        opacity,
                    });
                }
            }
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn layout() -> Layout {
        toml::from_str(include_str!(
            "../../assets/art/weather/clouds/production/layout.toml"
        ))
        .unwrap()
    }
    const ASPECTS: [f32; 4] = [2.0 / 3.0; 4];
    #[test]
    fn coverage_preserves_bank_identity_and_fills_only_the_overcast_ceiling() {
        let l = layout();
        let half = l.visible(0.5, 200.0, 100.0, [2560.0, 1440.0], &ASPECTS);
        let full = l.visible(1.0, 200.0, 100.0, [2560.0, 1440.0], &ASPECTS);
        assert!(
            half.iter()
                .any(|c| c.id.0 == Depth::MediumFar && c.rect[2] >= 1600.0 && c.opacity == 1.0)
        );
        for c in half {
            assert!(
                full.iter()
                    .any(|n| n.id == c.id && n.rect == c.rect && n.asset == c.asset)
            );
        }
        assert_eq!(Ceiling::opacity(0.5), 0.0);
        assert_eq!(Ceiling::opacity(1.0), 1.0);
        assert_eq!(Ceiling::opacity(f32::NAN), 0.0);
        for i in 0..1000 {
            assert!(
                Ceiling::opacity(i as f32 / 1000.0) <= Ceiling::opacity((i + 1) as f32 / 1000.0)
            );
        }
        let a = l.ceiling.uv(10.0, 30.0, [1120.0, 720.0]);
        let b = l.ceiling.uv(10.0, 30.0, [2560.0, 1440.0]);
        // The UV at the camera centre / rail datum is identical after resize.
        assert!(((a[0] + a[2]) * 0.5 - (b[0] + b[2]) * 0.5).abs() < 0.001);
        assert!((a[1] * 0.2 + a[3] * 0.8).abs() < 0.001);
    }
    #[test]
    fn resize_preserves_identity_and_world_anchors() {
        let l = layout();
        l.validate(&ASPECTS).unwrap();
        let a = l.visible(1.0, 123.0, 89.0, [1120.0, 720.0], &ASPECTS);
        assert!(!a.is_empty());
        let b = l.visible(1.0, 123.0, 89.0, [2560.0, 1440.0], &ASPECTS);
        for cloud in a {
            let other = b.iter().find(|c| c.id == cloud.id).unwrap();
            assert_eq!(cloud.asset, other.asset);
            assert!((other.rect[0] - cloud.rect[0] - 720.0).abs() < 0.001);
            assert!((other.rect[1] - cloud.rect[1] - 576.0).abs() < 0.001);
            assert_eq!(&cloud.rect[2..], &other.rect[2..]);
        }
    }
    #[test]
    fn camera_and_wind_have_separate_continuous_depth_contributions() {
        let l = layout();
        let at = |d, w| l.visible(1.0, d, w, [2560.0, 1440.0], &ASPECTS);
        let initial = at(100.0, 50.0);
        let camera = at(100.25, 50.0);
        let wind = at(100.0, 50.25);
        assert_eq!(initial, at(100.0, 50.0));
        assert!(
            l.layers
                .windows(2)
                .all(|p| p[0].camera_factor < p[1].camera_factor)
        );
        for c in initial {
            let layer = l.layers.iter().find(|l| l.depth == c.id.0).unwrap();
            for (changed, factor) in [(&camera, layer.camera_factor), (&wind, layer.wind_factor)] {
                if let Some(next) = changed.iter().find(|n| n.id == c.id) {
                    assert!((f64::from(c.rect[0] - next.rect[0]) - 0.25 * factor).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn long_travel_cell_crossings_are_culled_and_bounded() {
        let l = layout();
        for second in 0..=1800 {
            let a = l.visible(
                1.0,
                f64::from(second) * 5.2,
                f64::from(second) * 4.0,
                [4096.0, 2160.0],
                &ASPECTS,
            );
            assert!(a.len() <= MAX_CLOUDS);
            assert!(
                a.windows(2)
                    .all(|p| p[0].id != p[1].id && p[0].id.0 <= p[1].id.0)
            );
            for c in a {
                assert!(c.rect.iter().all(|v| v.is_finite()));
                assert!(c.rect[0] < 4096.0 && c.rect[0] + c.rect[2] > 0.0);
            }
        }
    }
    #[test]
    fn rejects_invalid_configuration_and_empty_sky_has_no_clouds() {
        let mut l = layout();
        assert!(
            l.visible(0.0, 0.0, 0.0, [1120.0, 720.0], &ASPECTS)
                .is_empty()
        );
        l.layers[0].spacing = f64::NAN;
        assert!(l.validate(&ASPECTS).is_err());
        l = layout();
        l.layers[0].assets = vec![4];
        assert!(l.validate(&ASPECTS).is_err());
        l = layout();
        l.layers.swap(0, 1);
        assert!(l.validate(&ASPECTS).is_err());
    }
}
