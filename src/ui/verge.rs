//! Sparse near-camera dressing, selected in world space and frozen by a stop.
use serde::Deserialize;

pub const MAX_QUADS: usize = 2;
#[derive(Clone, Debug, Deserialize)]
pub struct Profile {
    pub seed: u64,
    pub start: f64,
    pub spacing: f64,
    pub probability: f32,
    pub travel: f64,
    pub width: [f32; 2],
    pub foot_uv: f32,
    pub foot_below_crop: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub id: i64,
    pub rect: [f32; 4],
}
fn unit(mut v: u64) -> f32 {
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((v ^ (v >> 31)) >> 40) as f32 / 16_777_216.0
}
impl Profile {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.start.is_finite()
            || !(0.0..=1e9).contains(&self.start)
            || !self.spacing.is_finite()
            || !(7000.0..=1e6).contains(&self.spacing)
            || !(0.0..=1.0).contains(&self.probability)
            || !(90.0..=400.0).contains(&self.travel)
            || self.width.iter().any(|w| !(1.0..=1000.0).contains(w))
            || self.width[0] > self.width[1]
            || !(0.0..=1.0).contains(&self.foot_uv)
            || !(0.0..=200.0).contains(&self.foot_below_crop)
        {
            return Err("invalid near-camera verge profile");
        }
        Ok(())
    }
    pub fn visible(&self, journey: f64, screen: [f32; 2], aspect: f32) -> Vec<Placement> {
        if !journey.is_finite()
            || journey.abs() > 1e9
            || screen.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || screen[0] > 4096.0
            || !aspect.is_finite()
            || aspect <= 0.0
        {
            return Vec::new();
        }
        let distance = journey * self.travel;
        let extent = f64::from(screen[0] + self.width[1]) * 0.5;
        let first = (((distance - self.start - extent) / self.spacing).floor() as i64 - 1).max(0);
        let last = ((distance - self.start + extent) / self.spacing).ceil() as i64 + 1;
        let mut result = Vec::with_capacity(MAX_QUADS);
        for id in first..=last {
            let key = self.seed ^ (id as u64).wrapping_mul(7919);
            if unit(key) >= self.probability {
                continue;
            }
            let anchor = self.start
                + id as f64 * self.spacing
                + f64::from(unit(key ^ 91) - 0.5) * self.spacing * 0.3;
            let width = self.width[0] + unit(key ^ 33) * (self.width[1] - self.width[0]);
            let height = width * aspect;
            let x = (f64::from(screen[0]) * 0.5 + anchor - distance) as f32 - width * 0.5;
            if x + width <= 0.0 || x >= screen[0] {
                continue;
            }
            let y = screen[1] + self.foot_below_crop - height * self.foot_uv;
            result.push(Placement {
                id,
                rect: [x, y, width, height],
            });
        }
        debug_assert!(result.len() <= MAX_QUADS);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Profile {
        toml::from_str(include_str!(
            "../../assets/art/scenery/london-country/production/verge.toml"
        ))
        .unwrap()
    }
    #[test]
    fn passing_grass_is_sparse_fast_stable_and_culled_over_thirty_minutes() {
        let p = profile();
        p.validate().unwrap();
        let mut seen = 0;
        let mut empty = 0;
        for tick in 0..18000 {
            let d = tick as f64 * 0.42;
            let a = p.visible(d, [1120.0, 720.0], 2.0 / 3.0);
            if a.is_empty() {
                empty += 1;
            }
            for item in &a {
                seen += 1;
                assert!(d > 180.0, "no countryside plants in the station");
                let b = p.visible(d, [2560.0, 1440.0], 2.0 / 3.0);
                let b = b.iter().find(|b| b.id == item.id).unwrap();
                assert!((b.rect[0] - item.rect[0] - 720.0).abs() < 0.001);
                assert_eq!(&b.rect[2..], &item.rect[2..]);
                assert!((b.rect[1] - item.rect[1] - 720.0).abs() < 0.001);
                assert_eq!(a, p.visible(d, [1120.0, 720.0], 2.0 / 3.0));
                if let Some(next) = p
                    .visible(d + 0.001, [1120.0, 720.0], 2.0 / 3.0)
                    .iter()
                    .find(|b| b.id == item.id)
                {
                    assert!((item.rect[0] - next.rect[0] - 0.23).abs() < 0.001);
                }
            }
            assert!(p.visible(d, [4096.0, 2160.0], 2.0 / 3.0).len() <= MAX_QUADS);
        }
        assert!(seen > 500);
        assert!(
            empty > 14400,
            "at least 80% of a representative ride stays clear"
        );
    }
    #[test]
    fn invalid_profiles_and_nonfinite_motion_are_rejected() {
        let mut p = profile();
        p.spacing = 100.0;
        assert!(p.validate().is_err());
        p = profile();
        p.probability = f32::NAN;
        assert!(p.validate().is_err());
        p = profile();
        assert!(p.visible(f64::NAN, [1120.0, 720.0], 2.0 / 3.0).is_empty());
        p.probability = 0.0;
        assert!(
            p.visible(217.157828315, [1120.0, 720.0], 2.0 / 3.0)
                .is_empty()
        );
    }
}
