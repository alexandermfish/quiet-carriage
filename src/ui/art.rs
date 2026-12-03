//! Embedded artwork is decoded once, then reused as stable GPU texture handles.
use std::io::Cursor;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Artwork {
    pub window: Picture,
    pub train: Picture,
    pub hills: Picture,
    pub ground: Picture,
}

#[derive(Clone, Debug)]
pub struct Picture {
    pub pixels: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
    pub contact: f32,
    pub opaque_top: f32,
}

impl Artwork {
    pub fn load() -> Self {
        Self {
            window: picture(include_bytes!("../../assets/art/window.png")),
            train: picture(include_bytes!("../../assets/art/train-painted.png")),
            hills: picture(include_bytes!("../../assets/art/hills-painted.png")),
            ground: picture(include_bytes!("../../assets/art/ground-painted.png")),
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
    let mut last_contact = height - 1;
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
        if count * 100 >= width as usize * 2 {
            last_contact = y as u32;
        }
    }
    Picture {
        contact: last_contact as f32 / height as f32,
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
    fn art_is_bounded_and_the_window_really_has_an_opening() {
        for bytes in [
            include_bytes!("../../assets/art/window.png").as_slice(),
            include_bytes!("../../assets/art/train-painted.png").as_slice(),
            include_bytes!("../../assets/art/hills-painted.png").as_slice(),
            include_bytes!("../../assets/art/ground-painted.png").as_slice(),
        ] {
            let (w, h, pixels) = decode(bytes);
            assert!(w <= 2304 && h <= 1536);
            assert_eq!(pixels.len(), w as usize * h as usize * 4);
        }
        let (w, h, pixels) = decode(include_bytes!("../../assets/art/window.png"));
        let center = ((h / 2 * w + w / 2) * 4) as usize;
        assert_eq!(
            pixels[center + 3],
            0,
            "landscape must show through the window"
        );
        let (w, _, ground) = decode(include_bytes!("../../assets/art/ground-painted.png"));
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
