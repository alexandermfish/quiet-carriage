//! Shared scene layout: stable adjacent tile boundaries and explicit material roles.
use super::art::{Artwork, Picture};
use crate::scene::ViewMode;
use iced::{Point, Rectangle, Size};

#[derive(Debug, Clone)]
pub struct Quad {
    pub rect: Rectangle,
    pub image: usize,
    pub kind: u32,
    pub mirrored: bool,
    pub variant: f32,
    pub opacity: f32,
}
#[allow(clippy::too_many_arguments)]
fn strip(
    quads: &mut Vec<Quad>,
    picture: &Picture,
    viewport: f32,
    width: f32,
    y: f32,
    distance: f64,
    image: usize,
    kind: u32,
) {
    let tiles = TileRun::new(distance, width);
    let height = (tiles.width * picture.height as f32 / picture.width as f32).round();
    for i in 0..=(viewport / tiles.width).ceil() as u64 {
        quads.push(Quad {
            rect: Rectangle::new(
                Point::new(tiles.x(i), y.floor()),
                Size::new(tiles.width, height),
            ),
            image,
            kind,
            opacity: 1.0,
            variant: 0.0,
            mirrored: (tiles.first + i) % 2 == 1,
        });
    }
}
pub fn layout(
    art: &Artwork,
    view: ViewMode,
    travel: f64,
    bounds: Size,
    weather: crate::environment::Weather,
    cloud_travel: f64,
) -> Vec<Quad> {
    let mut quads = vec![Quad {
        rect: Rectangle::new(Point::ORIGIN, bounds),
        image: 0,
        kind: 0,
        opacity: 1.0,
        variant: 0.0,
        mirrored: false,
    }];
    // Continuous logical scaling avoids the old speed jump at 800px width.
    let pixel = (bounds.width / 466.0).max(1.0);
    let baseline = (bounds.height
        * if view == ViewMode::Outside {
            0.74
        } else {
            0.86
        })
    .floor();
    let tile_width = 512.0 * pixel;
    for cloud in crate::environment::clouds::field(
        weather.cloud,
        cloud_travel + travel * 1.5,
        [bounds.width, bounds.height],
    ) {
        quads.push(Quad {
            rect: Rectangle::new(
                Point::new(cloud.x, cloud.y),
                Size::new(cloud.width, cloud.height),
            ),
            image: 0,
            kind: 1,
            mirrored: false,
            variant: cloud.variant,
            opacity: cloud.opacity,
        });
    }
    let hills_width =
        tile_width.max(bounds.height * if view == ViewMode::Outside { 3.0 } else { 2.85 });
    let hills_h = hills_width * art.hills.height as f32 / art.hills.width as f32;
    strip(
        &mut quads,
        &art.hills,
        bounds.width,
        hills_width,
        baseline - hills_h * 0.95,
        travel * 12.0 * pixel as f64,
        0,
        2,
    );
    if view == ViewMode::Outside {
        let fraction = (1.0 - art.ground.opaque_top).max(0.05);
        let width = tile_width.max(
            (bounds.height - baseline) / fraction * art.ground.width as f32
                / art.ground.height as f32,
        );
        let h = width * art.ground.height as f32 / art.ground.width as f32;
        strip(
            &mut quads,
            &art.ground,
            bounds.width,
            width,
            baseline - h * art.ground.opaque_top,
            travel * 48.0 * pixel as f64,
            1,
            3,
        );
        quads.push(Quad {
            rect: train_bounds(bounds, &art.train),
            image: 2,
            kind: 4,
            opacity: 1.0,
            variant: 0.0,
            mirrored: false,
        });
    } else {
        let scale =
            (bounds.width / art.window.width as f32).max(bounds.height / art.window.height as f32);
        let size = Size::new(
            art.window.width as f32 * scale,
            art.window.height as f32 * scale,
        );
        quads.push(Quad {
            rect: Rectangle::new(
                Point::new(
                    (bounds.width - size.width) * 0.5,
                    (bounds.height - size.height) * 0.5,
                ),
                size,
            ),
            image: 3,
            kind: 5,
            opacity: 1.0,
            variant: 0.0,
            mirrored: false,
        });
    }
    quads
}
pub(super) fn train_bounds(bounds: Size, train: &Picture) -> Rectangle {
    let width = (bounds.width * 0.92).floor();
    let height = (width * train.height as f32 / train.width as f32).floor();
    Rectangle::new(
        Point::new(
            bounds.width * 0.035,
            ((bounds.height * 0.74).floor() - height * train.contact).floor(),
        ),
        Size::new(width, height),
    )
}
// Quantize the shared width and offset once. Rounding each origin while retaining
// a fractional image width leaves subpixel holes or overlaps at the joins.
struct TileRun {
    width: f32,
    first: u64,
    offset: f32,
}

impl TileRun {
    fn new(distance: f64, width: f32) -> Self {
        let width = width.round().max(1.0);
        let (first, offset) = phase(distance, width);
        Self {
            width,
            first,
            offset: offset.floor(),
        }
    }

    fn x(&self, copy: u64) -> f32 {
        copy as f32 * self.width - self.offset
    }
}

fn phase(distance: f64, width: f32) -> (u64, f32) {
    (
        (distance / width as f64).floor() as u64,
        distance.rem_euclid(width as f64) as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_layout_keeps_track_outside_and_stays_bounded() {
        let art = Artwork::load();
        for size in [
            Size::new(760., 600.),
            Size::new(931., 987.),
            Size::new(1920., 1080.),
        ] {
            for view in [ViewMode::Outside, ViewMode::Window] {
                let quads = layout(
                    &art,
                    view,
                    1000.,
                    size,
                    crate::environment::Weather::default(),
                    0.0,
                );
                assert!(quads.len() < 128);
                assert_eq!(quads.iter().any(|q| q.kind == 3), view == ViewMode::Outside);
                assert_eq!(quads.iter().any(|q| q.kind == 4), view == ViewMode::Outside);
                assert_eq!(quads.iter().any(|q| q.kind == 5), view == ViewMode::Window);
                assert!(
                    quads
                        .iter()
                        .all(|q| q.rect.width > 0. && q.rect.height > 0.)
                );
            }
        }
    }

    #[test]
    fn scrolling_keeps_the_next_tile_in_place_when_a_copy_leaves() {
        let width = 512.0;
        let (before, offset) = phase(511.75, width);
        assert_eq!(before, 0);
        let next_tile_x = width - offset;
        let (after, new_offset) = phase(512.25, width);
        assert_eq!(after, 1);
        assert!((next_tile_x - (-new_offset) - 0.5).abs() < 0.001);
        assert_eq!(phase(1024.0, width), (2, 0.0));
    }

    #[test]
    fn fractional_viewport_scales_cannot_open_holes_between_tiles() {
        for width in [512.0, 1623.187, 2072.7, 2867.49] {
            for distance in [0.0, 0.51, 734.2, 2072.69, 2072.71, 8452.9] {
                let tiles = TileRun::new(distance, width);
                for copy in 0..4 {
                    assert_eq!(tiles.x(copy) + tiles.width, tiles.x(copy + 1));
                    assert_eq!(tiles.x(copy).fract(), 0.0);
                }
            }
        }
        let before = TileRun::new(2072.99, 2072.7);
        let after = TileRun::new(2073.01, 2072.7);
        assert_eq!(before.first + 1, after.first);
        assert_eq!(before.x(1) - after.x(0), 1.0);
    }
}
