//! One explicit draft export; source, approval and regional placement are separate.
use super::{Picture, decode_checked, registered_picture};
use crate::ui::verge::Profile;
const PNG: &[u8] = include_bytes!(
    "../../../assets/art/scenery/london-country/production/exports/passing-verge/r001/grass.png"
);
#[derive(Clone, Debug)]
pub struct Verge {
    pub picture: Picture,
    pub profile: Profile,
}
impl Verge {
    pub fn load() -> Self {
        let (w, h, pixels) = decode_checked(PNG, true).expect("bounded RGBA verge export");
        let profile: Profile = toml::from_str(include_str!(
            "../../../assets/art/scenery/london-country/production/verge.toml"
        ))
        .expect("compiled regional verge");
        profile.validate().expect("bounded regional verge geometry");
        Self {
            picture: registered_picture(w, h, pixels),
            profile,
        }
    }
    pub fn aspect(&self) -> f32 {
        self.picture.height as f32 / self.picture.width as f32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    #[test]
    fn draft_source_is_intact_and_all_visible_grass_clears_the_mechanism() {
        let v = Verge::load();
        let manifest: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/art/scenery/london-country/production/verge.json"
        ))
        .unwrap();
        assert_eq!(
            manifest["sha256"],
            Sha256::digest(PNG)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        assert_eq!(manifest["status"], "draft");
        assert_eq!(v.picture.pixels.len(), 6 * 1024 * 1024);
        let top = v
            .picture
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .position(|p| p[3] > 16)
            .unwrap()
            / v.picture.width as usize;
        for h in [600.0, 720.0, 987.0, 1440.0, 2160.0] {
            let height = v.profile.width[1] * v.aspect();
            let y = h + v.profile.foot_below_crop - height * v.profile.foot_uv;
            assert!(y + height * top as f32 / v.picture.height as f32 > h * 0.8 + 8.0);
        }
    }
}
