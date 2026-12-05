//! Embedded artwork is decoded once, then reused as stable GPU texture handles.
use std::io::Cursor;
use std::sync::Arc;
mod binding;
mod clouds;
pub(super) mod study;
mod verge;

#[derive(Clone, Copy, Debug)]
pub struct LandPlacement {
    pub scale: f32,
    pub top: f32,
    pub travel: f64,
}

struct Country {
    hills: Picture,
    far: LandPlacement,
    middle: Vec<MiddleLayer>,
}

#[derive(Clone, Debug)]
pub struct MiddleLayer {
    pub id: String,
    pub picture: Picture,
    pub layer: super::composition::Layer,
}

#[derive(Clone, Debug)]
pub struct Artwork {
    pub clouds: clouds::Clouds,
    pub verge: verge::Verge,
    pub study: Option<study::Study>,
    pub train: Picture,
    pub hills: Picture,
    pub fields: Picture,
    pub far: LandPlacement,
    pub middle: Vec<MiddleLayer>,
    pub ground: Picture,
    pub london_station: Picture,
    pub london_track: Picture,
    pub london_platform: Picture,
    pub london_shed_bays: Picture,
    pub london_platform_bays: Picture,
    pub london_city: Picture,
}

#[derive(Clone, Debug)]
pub struct Picture {
    pub pixels: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
    pub opaque_top: f32,
}

impl Artwork {
    pub fn verge_texture(&self) -> usize {
        self.cloud_texture_start() + self.clouds.pictures.len()
    }
    pub fn cloud_texture_start(&self) -> usize {
        9 + self.middle.len() + self.study.as_ref().map_or(0, |s| s.layers.len())
    }
    pub fn load_study(
        &mut self,
        root: &std::path::Path,
        path: &std::path::Path,
    ) -> Result<(), String> {
        self.study = Some(study::Study::load(root, path)?);
        Ok(())
    }
    pub fn load() -> Self {
        Self::with_country(None)
    }

    /// Explicit input is authoritative; absent default files use embedded art.
    pub fn load_selected(
        root: &std::path::Path,
        explicit: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        let default =
            std::path::Path::new("assets/art/scenery/london-country/production/assets.toml");
        let selected = explicit.or_else(|| root.join(default).exists().then_some(default));
        match selected {
            Some(path) => {
                binding::load(root, path).map(|country| Self::with_country(Some(country)))
            }
            None => Ok(Self::load()),
        }
    }

    fn with_country(country: Option<Country>) -> Self {
        let country = country.unwrap_or_else(|| {
            let fields = picture(include_bytes!(
                "../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/downland-fields.png"
            ));
            Country {
                hills: picture(include_bytes!(
                    "../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/downland-far.png"
                )),
                far: LandPlacement {
                    scale: 1.0,
                    top: -627.0,
                    travel: 0.8,
                },
                middle: vec![MiddleLayer {
                    id: "downland-fields".into(),
                    picture: fields,
                    layer: super::composition::Layer {
                        width: 2172.0,
                        height: 724.0,
                        top: -362.0,
                        travel: 3.5,
                        mode: super::composition::Mode::Loop,
                    },
                }],
            }
        });
        Self {
            clouds: clouds::Clouds::load(),
            verge: verge::Verge::load(),
            study: None,
            train: picture(include_bytes!("../../assets/art/train-mechanical.png")),
            hills: country.hills,
            fields: country.middle[0].picture.clone(),
            far: country.far,
            middle: country.middle,
            ground: picture(include_bytes!(
                "../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png"
            )),
            london_station: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/station/r001/london-station-backdrop.png"
            )),
            london_track: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/station/r001/london-station-track.png"
            )),
            london_platform: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/station/r001/london-near-platform.png"
            )),
            london_shed_bays: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/station/r001/london-shed-bays.png"
            )),
            london_platform_bays: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/station/r001/london-platform-bays.png"
            )),
            london_city: picture(include_bytes!(
                "../../assets/art/scenery/london/production/exports/town/r001/london-exit-city.png"
            )),
        }
    }
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    decode_checked(bytes, false).expect("validated embedded PNG")
}

fn decode_checked(bytes: &[u8], rgba_only: bool) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let header = reader.info();
    if header.width == 0 || header.height == 0 || header.width > 2304 || header.height > 1536 {
        return Err("PNG dimensions exceed runtime bounds".into());
    }
    if rgba_only
        && (header.color_type != png::ColorType::Rgba || header.bit_depth != png::BitDepth::Eight)
    {
        return Err("production PNG must be RGBA8".into());
    }
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("unbounded PNG")?];
    let info = reader.next_frame(&mut pixels).map_err(|e| e.to_string())?;
    pixels.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255])
            .collect(),
        _ => return Err("art must be RGB or RGBA".into()),
    };
    Ok((info.width, info.height, rgba))
}

fn picture(bytes: &[u8]) -> Picture {
    let (width, height, pixels) = decode(bytes);
    registered_picture(width, height, pixels)
}

fn registered_picture(width: u32, height: u32, pixels: Vec<u8>) -> Picture {
    let rows = pixels.chunks_exact(width as usize * 4);
    let mut first_dense = None;
    for (y, row) in rows.enumerate() {
        let count = row
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] >= 250)
            .count();
        if count * 100 >= width as usize * 90 && first_dense.is_none() {
            first_dense = Some(y);
        }
    }
    Picture {
        opaque_top: first_dense.unwrap_or(0) as f32 / height as f32,
        pixels: Arc::from(pixels),
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn station_foot_alpha_identifies_the_baked_exit_feather_without_erasing_sky() {
        let station = picture(include_bytes!(
            "../../assets/art/scenery/london/production/exports/station/r001/london-station-backdrop.png"
        ));
        let alpha = |x: usize, y: usize| station.pixels[(y * station.width as usize + x) * 4 + 3];
        for x in 1850..station.width as usize - 1 {
            let foot = alpha(x, station.height as usize - 1);
            assert!(foot > 0);
            assert_eq!(
                alpha(x, 900),
                foot,
                "solid wall shares column feather at {x}"
            );
            assert_eq!(alpha(x, 0), 0, "sky remains transparent at {x}");
        }
        assert_eq!(alpha(2000, 900), 66);
    }

    #[test]
    fn scene_textures_are_bounded_and_grassy_track_covers_the_bottom() {
        for bytes in [
            include_bytes!("../../assets/art/train-mechanical.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/downland-far.png")
                .as_slice(),
            include_bytes!("../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/downland-fields.png")
                .as_slice(),
            include_bytes!("../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png")
                .as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/station/r001/london-station-backdrop.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/station/r001/london-station-track.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/station/r001/london-near-platform.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/station/r001/london-shed-bays.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/station/r001/london-platform-bays.png").as_slice(),
            include_bytes!("../../assets/art/scenery/london/production/exports/town/r001/london-exit-city.png").as_slice(),
        ] {
            let (w, h, pixels) = decode(bytes);
            assert!(w <= 2304 && h <= 1536);
            assert_eq!(pixels.len(), w as usize * h as usize * 4);
        }
        let (w, _, ground) = decode(include_bytes!(
            "../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png"
        ));
        let bottom = &ground[ground.len() - w as usize * 4..];
        let opaque = bottom
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] >= 250)
            .count();
        assert!(
            opaque * 100 >= w as usize * 98,
            "the foreground must finish at the lower edge, without an alpha fade"
        );
    }
}
