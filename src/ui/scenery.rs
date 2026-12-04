//! Shared scene layout: stable adjacent tile boundaries and explicit material roles.
use super::art::{Artwork, Picture};
use crate::scene::LondonDeparture;
use iced::{Point, Rectangle, Size};

const TRACK_PIXELS_PER_UNIT: f64 = 112.0;
const LONDON_BACKDROP: u32 = 5;
const LONDON_TRACK: u32 = 6;
const LONDON_PLATFORM: u32 = 7;
const FADE_TO_BLACK: u32 = 8;
const FAR_LAND: u32 = 9;
const MIDDLE_LAND: u32 = 10;
const LONDON_SHED_SPEED: f64 = 0.92;
const LONDON_EXTENSION_WIDTH: f64 = 2048.0;
const LONDON_BACKDROP_SEAM: f32 = 255.0;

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
    let landscape = matches!(kind, FAR_LAND | MIDDLE_LAND);
    // The shader consumes the outer 12% as a shared join. Shorten the tile period
    // by that amount instead of stretching the remaining painting horizontally.
    let period = if landscape { width * 0.88 } else { width };
    let tiles = TileRun::new(distance, period);
    let source_width = if landscape {
        tiles.width / 0.88
    } else {
        tiles.width
    };
    let height = (source_width * picture.height as f32 / picture.width as f32).round();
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
            // Recognisable terrain keeps its orientation. Its shader overlaps quiet
            // edge zones periodically; reflection must not create paired ridges.
            mirrored: !matches!(kind, FAR_LAND | MIDDLE_LAND) && (tiles.first + i) % 2 == 1,
        });
    }
}
pub fn layout(
    art: &Artwork,
    travel: f64,
    london: LondonDeparture,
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
    let baseline = (bounds.height * 0.74).floor();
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
    let track_offset = track_distance(travel);
    let terminal_origin = f64::from(bounds.width) * 0.5 - 1320.0 + LONDON_EXTENSION_WIDTH;
    let station_x = (terminal_origin - track_offset).floor() as f32;
    let shed_x = (terminal_origin - track_offset * LONDON_SHED_SPEED).floor() as f32;
    if london.countryside() {
        strip(
            &mut quads,
            &art.hills,
            bounds.width,
            art.hills.width as f32,
            baseline - art.hills.height as f32 * 0.75,
            travel * 0.8,
            0,
            FAR_LAND,
        );
        strip(
            &mut quads,
            &art.fields,
            bounds.width,
            art.fields.width as f32,
            baseline - art.fields.height as f32 * 0.5,
            travel * 3.5,
            9,
            MIDDLE_LAND,
        );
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
            track_offset,
            1,
            3,
        );
    } else {
        // Keep the city behind the shed as it clears the frame. The retaining-wall
        // cap and station masonry share the same rail-relative horizon.
        strip(
            &mut quads,
            &art.london_city,
            bounds.width,
            art.london_city.width as f32,
            baseline - 518.0,
            track_offset * 0.44,
            8,
            LONDON_BACKDROP,
        );
        place_london_layer(
            &mut quads,
            &art.london_shed_bays,
            Point::new(shed_x - LONDON_EXTENSION_WIDTH as f32, baseline - 950.0),
            6,
            LONDON_BACKDROP,
            0.0,
        );
        place_london_layer(
            &mut quads,
            &art.london_station,
            Point::new(shed_x + LONDON_BACKDROP_SEAM, baseline - 950.0),
            3,
            LONDON_BACKDROP,
            0.0,
        );
        let track_start = quads.len();
        strip(
            &mut quads,
            &art.london_track,
            bounds.width,
            art.london_track.width as f32,
            baseline,
            track_offset,
            4,
            LONDON_TRACK,
        );
        for tile in &mut quads[track_start..] {
            tile.rect.height = tile.rect.height.max(bounds.height - baseline);
        }
    }
    quads.push(Quad {
        rect: train_bounds(bounds, &art.train),
        image: 2,
        kind: 4,
        opacity: 1.0,
        variant: 0.0,
        mirrored: false,
    });
    if !london.countryside() {
        // The near coping is above rail height and in front of the running gear.
        place_london_layer(
            &mut quads,
            &art.london_platform_bays,
            Point::new(
                station_x - art.london_platform_bays.width as f32,
                baseline - 27.0,
            ),
            7,
            LONDON_PLATFORM,
            bounds.height,
        );
        place_london_layer(
            &mut quads,
            &art.london_platform,
            Point::new(station_x, baseline - 27.0),
            5,
            LONDON_PLATFORM,
            bounds.height,
        );
    }
    let fade = london.fade();
    if fade > 0.0 {
        quads.push(Quad {
            rect: Rectangle::new(Point::ORIGIN, bounds),
            image: 0,
            kind: FADE_TO_BLACK,
            opacity: 1.0,
            variant: fade,
            mirrored: false,
        });
    }
    quads
}

fn place_london_layer(
    quads: &mut Vec<Quad>,
    picture: &Picture,
    origin: Point,
    image: usize,
    kind: u32,
    viewport_bottom: f32,
) {
    let width = picture.width as f32;
    if origin.x + width <= 0.0 {
        return;
    }
    quads.push(Quad {
        rect: Rectangle::new(
            origin,
            Size::new(
                width,
                (picture.height as f32).max(viewport_bottom - origin.y),
            ),
        ),
        image,
        kind,
        opacity: 1.0,
        variant: 0.0,
        mirrored: false,
    });
}

pub(super) fn train_bounds(bounds: Size, train: &Picture) -> Rectangle {
    // Measured on the mechanical draft. Keep the coach at its reviewed 121px height.
    const RIGHT_EDGE: f32 = 2074.0;
    const WHEEL_CONTACT: f32 = 594.0;
    let scale = (121.0_f32 / (WHEEL_CONTACT - 251.0)).min(bounds.width * 0.9 / train.width as f32);
    let right = (bounds.width * 0.5 + 396.0).min(bounds.width - 42.0);
    Rectangle::new(
        Point::new(
            (right - RIGHT_EDGE * scale).floor(),
            ((bounds.height * 0.74).floor() - WHEEL_CONTACT * scale).floor(),
        ),
        Size::new(train.width as f32 * scale, train.height as f32 * scale),
    )
}

pub(super) fn track_distance(travel: f64) -> f64 {
    (travel * TRACK_PIXELS_PER_UNIT).floor()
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
    fn countryside_depths_move_independently_without_reflected_landmarks() {
        let art = Artwork::load();
        let outside = |travel| {
            layout(
                &art,
                travel,
                LondonDeparture::at_preview_distance(travel),
                Size::new(1920.0, 1080.0),
                crate::environment::Weather::default(),
                0.0,
            )
        };
        let before = outside(100.0);
        let after = outside(110.0);
        for kind in [FAR_LAND, MIDDLE_LAND] {
            let quad = before.iter().find(|quad| quad.kind == kind).unwrap();
            let picture = if kind == FAR_LAND {
                &art.hills
            } else {
                &art.fields
            };
            let horizontal_scale = quad.rect.width / (picture.width as f32 * 0.88);
            let vertical_scale = quad.rect.height / picture.height as f32;
            assert!((horizontal_scale - vertical_scale).abs() < 0.002);
            assert!(before.iter().filter(|quad| quad.kind == kind).count() >= 2);
            assert!(
                before
                    .iter()
                    .chain(&after)
                    .filter(|quad| quad.kind == kind)
                    .all(|quad| !quad.mirrored)
            );
        }
        let x = |quads: &[Quad], kind| quads.iter().find(|quad| quad.kind == kind).unwrap().rect.x;
        assert_eq!(x(&before, FAR_LAND) - x(&after, FAR_LAND), 8.0);
        assert_eq!(x(&before, MIDDLE_LAND) - x(&after, MIDDLE_LAND), 35.0);
        let far = before
            .iter()
            .position(|quad| quad.kind == FAR_LAND)
            .unwrap();
        let middle = before
            .iter()
            .position(|quad| quad.kind == MIDDLE_LAND)
            .unwrap();
        let track = before.iter().position(|quad| quad.kind == 3).unwrap();
        assert!(far < middle && middle < track);
    }

    #[test]
    fn material_layout_keeps_track_and_train_in_bounds() {
        let art = Artwork::load();
        for size in [
            Size::new(760., 600.),
            Size::new(931., 987.),
            Size::new(1920., 1080.),
        ] {
            let quads = layout(
                &art,
                1000.,
                LondonDeparture::at_preview_distance(1000.),
                size,
                crate::environment::Weather::default(),
                0.0,
            );
            assert!(quads.len() < 128);
            assert!(quads.iter().any(|q| q.kind == 3));
            assert!(quads.iter().any(|q| q.kind == 4));
            assert!(
                quads
                    .iter()
                    .all(|q| q.rect.width > 0. && q.rect.height > 0.)
            );
        }
    }

    #[test]
    fn station_platform_occludes_the_train_and_rail_then_exposes_the_urban_track() {
        let art = Artwork::load();
        let bounds = Size::new(1120.0, 720.0);
        let outside = |distance| {
            layout(
                &art,
                distance,
                LondonDeparture::at_preview_distance(distance),
                bounds,
                crate::environment::Weather::default(),
                0.0,
            )
        };

        let berth = outside(0.0);
        let track = berth
            .iter()
            .position(|quad| quad.kind == LONDON_TRACK)
            .unwrap();
        let train = berth.iter().position(|quad| quad.kind == 4).unwrap();
        let platform = berth
            .iter()
            .position(|quad| quad.kind == LONDON_PLATFORM)
            .unwrap();
        assert!(track < train && train < platform);
        assert_eq!(berth[track].rect.y, (bounds.height * 0.74).floor());
        assert!(berth[platform].rect.y < berth[track].rect.y);
        assert!(berth[platform].rect.x <= 0.0);
        assert!(berth[platform].rect.x + berth[platform].rect.width >= bounds.width);

        let throat = outside(30.0);
        assert!(throat.iter().any(|quad| quad.kind == LONDON_TRACK));
        assert!(throat.iter().all(|quad| quad.kind != LONDON_PLATFORM));
        assert!(
            outside(100.0)
                .iter()
                .all(|quad| !matches!(quad.kind, LONDON_BACKDROP | LONDON_TRACK | LONDON_PLATFORM))
        );
    }

    #[test]
    fn station_passes_once_and_keeps_its_scale_at_different_window_widths() {
        let art = Artwork::load();
        let station = |distance, width| {
            layout(
                &art,
                distance,
                LondonDeparture::at_preview_distance(distance),
                Size::new(width, 720.0),
                crate::environment::Weather::default(),
                0.0,
            )
            .into_iter()
            .find(|quad| quad.image == 6 || quad.image == 3)
        };
        let berth = station(0.0, 1120.0).unwrap();
        let departure = station(1.0, 1120.0).unwrap();
        let wide = station(0.0, 1920.0).unwrap();
        assert_eq!(
            departure.rect.x,
            berth.rect.x - (TRACK_PIXELS_PER_UNIT * LONDON_SHED_SPEED).ceil() as f32
        );
        assert_eq!(wide.rect.width, berth.rect.width);
        assert_eq!(wide.rect.y, berth.rect.y);
        assert!(station(50.0, 1920.0).is_none());
        assert!(station(1000.0, 1920.0).is_none());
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
