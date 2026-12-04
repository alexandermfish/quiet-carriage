//! Embedded artwork is decoded once, then reused as stable GPU texture handles.
use std::io::Cursor;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Artwork {
    pub train: Picture,
    pub hills: Picture,
    pub fields: Picture,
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
    pub fn load() -> Self {
        Self {
            train: picture(include_bytes!("../../assets/art/train-mechanical.png")),
            hills: picture(include_bytes!(
                "../../assets/art/drafts/downland-depth/r001/downland-far.png"
            )),
            fields: picture(include_bytes!(
                "../../assets/art/drafts/downland-depth/r001/downland-fields.png"
            )),
            ground: picture(include_bytes!(
                "../../assets/art/drafts/daytime-routes/grassy-track-bed.png"
            )),
            london_station: picture(include_bytes!(
                "../../assets/art/london-station-backdrop.png"
            )),
            london_track: picture(include_bytes!("../../assets/art/london-station-track.png")),
            london_platform: picture(include_bytes!("../../assets/art/london-near-platform.png")),
            london_shed_bays: picture(include_bytes!("../../assets/art/london-shed-bays.png")),
            london_platform_bays: picture(include_bytes!(
                "../../assets/art/london-platform-bays.png"
            )),
            london_city: picture(include_bytes!("../../assets/art/london-exit-city.png")),
        }
    }
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("validated embedded PNG header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("bounded embedded PNG")];
    let info = reader
        .next_frame(&mut pixels)
        .expect("validated embedded PNG pixels");
    pixels.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255])
            .collect(),
        _ => panic!("Embedded art must be RGB or RGBA"),
    };
    (info.width, info.height, rgba)
}

fn picture(bytes: &[u8]) -> Picture {
    let (width, height, pixels) = decode(bytes);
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
    fn scene_textures_are_bounded_and_grassy_track_covers_the_bottom() {
        for bytes in [
            include_bytes!("../../assets/art/train-mechanical.png").as_slice(),
            include_bytes!("../../assets/art/drafts/downland-depth/r001/downland-far.png")
                .as_slice(),
            include_bytes!("../../assets/art/drafts/downland-depth/r001/downland-fields.png")
                .as_slice(),
            include_bytes!("../../assets/art/drafts/daytime-routes/grassy-track-bed.png")
                .as_slice(),
            include_bytes!("../../assets/art/london-station-backdrop.png").as_slice(),
            include_bytes!("../../assets/art/london-station-track.png").as_slice(),
            include_bytes!("../../assets/art/london-near-platform.png").as_slice(),
            include_bytes!("../../assets/art/london-shed-bays.png").as_slice(),
            include_bytes!("../../assets/art/london-platform-bays.png").as_slice(),
            include_bytes!("../../assets/art/london-exit-city.png").as_slice(),
        ] {
            let (w, h, pixels) = decode(bytes);
            assert!(w <= 2304 && h <= 1536);
            assert_eq!(pixels.len(), w as usize * h as usize * 4);
        }
        let (w, _, ground) = decode(include_bytes!(
            "../../assets/art/drafts/daytime-routes/grassy-track-bed.png"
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
