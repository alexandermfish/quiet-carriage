//! Shared scene layout: stable adjacent tile boundaries and explicit material roles.
use super::art::{Artwork, Picture};
use crate::scene::LondonDeparture;
use iced::{Point, Rectangle, Size};

const TRACK_PIXELS_PER_UNIT: f64 = 112.0;
const LONDON_BACKDROP: u32 = 5;
const LONDON_TRACK: u32 = 6;
const LONDON_PLATFORM: u32 = 7;
const FAR_LAND: u32 = 9;
const MIDDLE_LAND: u32 = 10;
const STATION_BACKDROP: u32 = 11;
pub(super) const PAINTED_CLOUD: u32 = 13;
pub(super) const CLOUD_CEILING: u32 = 14;
pub(super) const PASSING_VERGE: u32 = 15;
const LONDON_SHED_SPEED: f64 = 0.92;
const LONDON_EXTENSION_WIDTH: f64 = 2048.0;
const LONDON_BACKDROP_SEAM: f32 = 255.0;
const RAILWAY_SCALE: f32 = 0.8;
const GROUND_WORLD_WIDTH: f32 = 1232.0;
const BACKGROUND_TRAVEL: f64 = 0.8;
// Outside the widest supported crop when the finite city exit starts.
const CITY_EXIT_AHEAD: f64 = 2560.0;

/// One projection for train, rails and station structures. Painted distant layers
/// retain their independently authored scale; resize reveals more of the world.
#[derive(Clone, Copy)]
struct RailCamera {
    bounds: Size,
}

impl RailCamera {
    fn rail(self) -> f32 {
        (self.bounds.height * 0.80).floor()
    }
    fn world_width(self) -> f32 {
        self.bounds.width / RAILWAY_SCALE
    }
    fn project(self, rect: Rectangle) -> Rectangle {
        let x = |value: f32| {
            ((value - self.world_width() * 0.5) * RAILWAY_SCALE + self.bounds.width * 0.5).floor()
        };
        let y = |value: f32| (self.rail() + value * RAILWAY_SCALE).floor();
        Rectangle::new(
            Point::new(x(rect.x), y(rect.y)),
            Size::new(
                x(rect.x + rect.width) - x(rect.x),
                y(rect.y + rect.height) - y(rect.y),
            ),
        )
    }
}

#[derive(Debug, Clone)]
pub struct Quad {
    pub rect: Rectangle,
    pub image: usize,
    pub kind: u32,
    pub mirrored: bool,
    pub variant: f32,
    pub opacity: f32,
    /// Normalized source endpoints, retaining the existing 48-byte GPU instance.
    pub uv: [f32; 4],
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
            uv: [0.0, 0.0, 1.0, 1.0],
            // Recognisable terrain keeps its orientation and original alpha edges.
            // Finite middle pieces use their separate authored composition path.
            mirrored: !matches!(kind, FAR_LAND | MIDDLE_LAND | LONDON_BACKDROP)
                && (tiles.first + i) % 2 == 1,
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
        uv: [0.0, 0.0, 1.0, 1.0],
    }];
    let camera = RailCamera { bounds };
    let baseline = camera.rail();
    let ceiling = &art.clouds.layout.ceiling;
    let cover = crate::environment::clouds::Ceiling::opacity(weather.cloud);
    if cover > 0.0 {
        quads.push(Quad {
            rect: Rectangle::new(Point::ORIGIN, bounds),
            image: art.cloud_texture_start() + ceiling.asset,
            kind: CLOUD_CEILING,
            mirrored: false,
            variant: 0.0,
            opacity: cover,
            uv: ceiling.uv(travel, cloud_travel, [bounds.width, bounds.height]),
        });
    }
    for cloud in art.clouds.layout.visible(
        weather.cloud,
        travel,
        cloud_travel,
        [bounds.width, bounds.height],
        &art.clouds.aspects,
    ) {
        let [x, y, width, height] = cloud.rect;
        quads.push(Quad {
            rect: Rectangle::new(Point::new(x, y), Size::new(width, height)),
            image: art.cloud_texture_start() + cloud.asset,
            kind: PAINTED_CLOUD,
            mirrored: false,
            variant: cloud.id.0 as u32 as f32 / 3.0,
            opacity: cloud.opacity,
            uv: [0.0, 0.0, 1.0, 1.0],
        });
    }
    let track_offset = travel * TRACK_PIXELS_PER_UNIT;
    let terminal_origin = f64::from(camera.world_width()) * 0.5 - 1320.0 + LONDON_EXTENSION_WIDTH;
    let station_x = (terminal_origin - track_offset) as f32;
    let shed_x = (terminal_origin - track_offset * LONDON_SHED_SPEED) as f32;
    let country_start = quads.len();
    let depth_scale = super::composition::BACKGROUND_SCALE;
    let depth_width = bounds.width / depth_scale;
    // Country continues behind the city; it is revealed spatially, never swapped
    // at a timer threshold or hidden by a full-screen blackout.
    {
        strip(
            &mut quads,
            &art.hills,
            depth_width,
            art.hills.width as f32 * art.far.scale,
            art.far.top,
            travel * art.far.travel * BACKGROUND_TRAVEL,
            0,
            FAR_LAND,
        );
        for (index, middle) in art.middle.iter().enumerate() {
            for piece in middle
                .layer
                .visible(travel * BACKGROUND_TRAVEL, depth_width, 0.0)
            {
                debug_assert!(piece.id.is_none_or(|id| !id.is_empty()));
                let [x, y, width, height] = piece.rect;
                quads.push(Quad {
                    rect: Rectangle::new(Point::new(x, y), Size::new(width, height)),
                    image: 9 + index,
                    kind: MIDDLE_LAND,
                    mirrored: false,
                    variant: 0.0,
                    opacity: 1.0,
                    uv: [0.0, 0.0, 1.0, 1.0],
                });
            }
        }
    }
    for quad in &mut quads[country_start..] {
        let right = ((quad.rect.x + quad.rect.width) * depth_scale).floor();
        let bottom = (baseline + (quad.rect.y + quad.rect.height) * depth_scale).floor();
        quad.rect.x = (quad.rect.x * depth_scale).floor();
        quad.rect.y = (baseline + quad.rect.y * depth_scale).floor();
        quad.rect.width = right - quad.rect.x;
        quad.rect.height = (bottom - quad.rect.y).max(1.0);
    }
    {
        let width = GROUND_WORLD_WIDTH;
        let h = width * art.ground.height as f32 / art.ground.width as f32;
        strip(
            &mut quads,
            &art.ground,
            camera.world_width(),
            width,
            -h * art.ground.opaque_top,
            track_offset,
            1,
            3,
        );
    }
    let city_edge = london.exit_distance().map(|start| {
        camera.world_width() * 0.5 + CITY_EXIT_AHEAD as f32
            - ((travel - start) * TRACK_PIXELS_PER_UNIT * 0.44) as f32
    });
    let city_start = quads.len();
    if city_edge.is_none_or(|edge| edge > 0.0) {
        // Keep the city behind the shed as it clears the frame. The retaining-wall
        // cap and station masonry share the same rail-relative horizon.
        strip(
            &mut quads,
            &art.london_city,
            camera.world_width(),
            art.london_city.width as f32,
            -518.0,
            track_offset * 0.44,
            8,
            LONDON_BACKDROP,
        );
        place_london_layer(
            &mut quads,
            &art.london_shed_bays,
            Point::new(shed_x - LONDON_EXTENSION_WIDTH as f32, -950.0),
            6,
            STATION_BACKDROP,
        );
        place_london_layer(
            &mut quads,
            &art.london_station,
            Point::new(shed_x + LONDON_BACKDROP_SEAM, -950.0),
            3,
            STATION_BACKDROP,
        );
        strip(
            &mut quads,
            &art.london_track,
            camera.world_width(),
            art.london_track.width as f32,
            0.0,
            track_offset,
            4,
            LONDON_TRACK,
        );
    }
    if let Some(edge) = city_edge {
        // Hard spatial reveal, preserving source UVs and full painted opacity.
        // A painted outskirts connector is still required to finish this boundary.
        for quad in &mut quads[city_start..] {
            clip_right(quad, edge);
        }
        quads.retain(|quad| quad.rect.width > 0.0);
    }
    quads.push(Quad {
        rect: moving_train_bounds(bounds, &art.train, travel),
        image: 2,
        kind: 4,
        opacity: 1.0,
        variant: 0.0,
        mirrored: false,
        uv: [0.0, 0.0, 1.0, 1.0],
    });
    {
        // The near coping is above rail height and in front of the running gear.
        place_london_layer(
            &mut quads,
            &art.london_platform_bays,
            Point::new(station_x - art.london_platform_bays.width as f32, -27.0),
            7,
            LONDON_PLATFORM,
        );
        place_london_layer(
            &mut quads,
            &art.london_platform,
            Point::new(station_x, -27.0),
            5,
            LONDON_PLATFORM,
        );
    }
    let mut projected = Vec::with_capacity(quads.len() + 8);
    for mut quad in quads {
        if matches!(
            quad.kind,
            3 | LONDON_BACKDROP | STATION_BACKDROP | LONDON_TRACK | LONDON_PLATFORM
        ) {
            quad.rect = camera.project(quad.rect);
        }
        projected.push(quad.clone());
        let picture = match quad.image {
            1 if quad.kind == 3 => Some(&art.ground),
            4 if quad.kind == LONDON_TRACK => Some(&art.london_track),
            5 if quad.kind == LONDON_PLATFORM => Some(&art.london_platform),
            7 if quad.kind == LONDON_PLATFORM => Some(&art.london_platform_bays),
            _ => None,
        };
        if let Some(picture) = picture {
            let bottom = quad.rect.y + quad.rect.height;
            if bottom < bounds.height {
                // Extend only the last painted support row. Rail, coping and
                // sleeper geometry keep the same scale in a tall crop.
                let last_row = (picture.height as f32 - 0.5) / picture.height as f32;
                quad.rect.y = bottom;
                quad.rect.height = bounds.height - bottom;
                quad.uv = [quad.uv[0], last_row, quad.uv[2], last_row];
                projected.push(quad);
            }
        }
    }
    if art.study.is_none() {
        let verge = &art.verge;
        for piece in verge
            .profile
            .visible(travel, [bounds.width, bounds.height], verge.aspect())
        {
            let [x, y, w, h] = piece.rect;
            projected.push(Quad {
                rect: Rectangle::new(Point::new(x, y), Size::new(w, h)),
                image: art.verge_texture(),
                kind: PASSING_VERGE,
                mirrored: false,
                variant: 0.0,
                opacity: 1.0,
                uv: [0.0, 0.0, 1.0, 1.0],
            });
        }
    }
    if let Some(study) = &art.study {
        let mut diagnostic: Vec<_> = projected
            .iter()
            .filter(|q| matches!(q.kind, 0 | PAINTED_CLOUD | CLOUD_CEILING))
            .cloned()
            .collect();
        diagnostic.extend(study_quads(study, travel, bounds, 9 + art.middle.len()));
        // Actual rail bed and train; the normal interface follows this shader.
        diagnostic.extend(projected.into_iter().filter(|q| matches!(q.kind, 3 | 4)));
        diagnostic
    } else {
        projected
    }
}

fn study_quads(
    study: &super::art::study::Study,
    travel: f64,
    bounds: Size,
    first_image: usize,
) -> Vec<Quad> {
    let rail = RailCamera { bounds }.rail();
    study
        .layers
        .iter()
        .enumerate()
        .filter_map(|(index, layer)| {
            let [x, y, width, height] = layer.rect;
            let project_x = |value: f64| {
                (f64::from(bounds.width) * 0.5
                    + (value - study.camera_origin - travel * layer.travel)
                        * f64::from(study.scale))
                .floor() as f32
            };
            let left = project_x(f64::from(x));
            let right = project_x(f64::from(x + width));
            if right <= 0.0 || left >= bounds.width {
                return None;
            }
            let top = (rail + y * study.scale).floor();
            let bottom = (rail + (y + height) * study.scale).floor();
            let padding = layer.padding as f32 / layer.picture.width as f32;
            Some(Quad {
                rect: Rectangle::new(Point::new(left, top), Size::new(right - left, bottom - top)),
                image: first_image + index,
                kind: 12,
                mirrored: false,
                variant: 0.0,
                opacity: 1.0,
                uv: [padding, 0.0, 1.0 - padding, 1.0],
            })
        })
        .collect()
}

fn clip_right(quad: &mut Quad, edge: f32) {
    let width = (edge - quad.rect.x).clamp(0.0, quad.rect.width);
    let fraction = width / quad.rect.width;
    if quad.mirrored {
        quad.uv[0] = quad.uv[2] - (quad.uv[2] - quad.uv[0]) * fraction;
    } else {
        quad.uv[2] = quad.uv[0] + (quad.uv[2] - quad.uv[0]) * fraction;
    }
    quad.rect.width = width;
}

pub(super) fn moving_train_bounds(bounds: Size, train: &Picture, travel: f64) -> Rectangle {
    let mut rect = train_bounds(bounds, train);
    rect.x += crate::motion::train_offset(travel);
    rect
}

fn place_london_layer(
    quads: &mut Vec<Quad>,
    picture: &Picture,
    origin: Point,
    image: usize,
    kind: u32,
) {
    let width = picture.width as f32;
    if origin.x + width <= 0.0 {
        return;
    }
    quads.push(Quad {
        rect: Rectangle::new(origin, Size::new(width, picture.height as f32)),
        image,
        kind,
        opacity: 1.0,
        variant: 0.0,
        mirrored: false,
        uv: [0.0, 0.0, 1.0, 1.0],
    });
}

pub(super) fn train_bounds(bounds: Size, train: &Picture) -> Rectangle {
    // Source anchors are unchanged; the common camera reduces the entire railway.
    const RIGHT_EDGE: f32 = 2074.0;
    const WHEEL_CONTACT: f32 = 594.0;
    let camera = RailCamera { bounds };
    let scale =
        (121.0_f32 / (WHEEL_CONTACT - 251.0)).min(camera.world_width() * 0.9 / train.width as f32);
    let right = (camera.world_width() * 0.5 + 396.0).min(camera.world_width() - 42.0);
    camera.project(Rectangle::new(
        Point::new((right - RIGHT_EDGE * scale).floor(), -WHEEL_CONTACT * scale),
        Size::new(train.width as f32 * scale, train.height as f32 * scale),
    ))
}

pub(super) fn track_distance(travel: f64) -> f64 {
    (travel * TRACK_PIXELS_PER_UNIT * f64::from(RAILWAY_SCALE)).floor()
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
    #[test]
    fn larger_train_drift_and_passing_verge_share_safe_native_layout() {
        let art = super::Artwork::load();
        for size in [
            [760.0, 600.0],
            [1120.0, 720.0],
            [2560.0, 1440.0],
            [4096.0, 2160.0],
        ] {
            let bounds = iced::Size::new(size[0], size[1]);
            let fixed = super::train_bounds(bounds, &art.train);
            for travel in [60.0, 180.0, 217.157828315, 257.004251273, 336.711560825] {
                let train = super::moving_train_bounds(bounds, &art.train, travel);
                assert_eq!(train.y, fixed.y);
                assert_eq!(train.size(), fixed.size());
                assert!((train.x - fixed.x - crate::motion::train_offset(travel)).abs() < 0.001);
                assert!(train.x >= 0.0 && train.x + train.width < bounds.width);
                let quads = super::layout(
                    &art,
                    travel,
                    crate::scene::LondonDeparture::at_preview_distance(travel),
                    bounds,
                    crate::environment::Weather {
                        cloud: 1.0,
                        ..Default::default()
                    },
                    100.0,
                );
                let train_index = quads.iter().position(|q| q.kind == 4).unwrap();
                for (i, q) in quads
                    .iter()
                    .enumerate()
                    .filter(|(_, q)| q.kind == super::PASSING_VERGE)
                {
                    assert!(i > train_index);
                    assert_eq!(q.image, art.verge_texture());
                    assert_eq!(q.opacity, 1.0);
                    assert!(!q.mirrored);
                }
                if travel > 200.0 {
                    assert!(quads.iter().any(|q| q.kind == super::PASSING_VERGE));
                }
                assert!(quads.len() <= 128);
            }
        }
    }
    #[test]
    fn painted_clouds_use_their_own_textures_behind_land_with_a_shared_quad_budget() {
        let art = super::Artwork::load();
        for size in [
            [760.0, 600.0],
            [1120.0, 720.0],
            [2560.0, 1440.0],
            [4096.0, 2160.0],
        ] {
            for travel in [0.0, 28.0, 88.0, 200.0, 8000.0] {
                let quads = super::layout(
                    &art,
                    travel,
                    crate::scene::LondonDeparture::at_preview_distance(travel),
                    iced::Size::new(size[0], size[1]),
                    crate::environment::Weather {
                        cloud: 1.0,
                        ..Default::default()
                    },
                    100.0,
                );
                assert!(quads.len() <= 128);
                let land = quads
                    .iter()
                    .position(|q| q.kind == super::FAR_LAND)
                    .unwrap();
                for (index, q) in quads
                    .iter()
                    .enumerate()
                    .filter(|(_, q)| matches!(q.kind, super::PAINTED_CLOUD | super::CLOUD_CEILING))
                {
                    assert!(index < land);
                    assert!(!q.mirrored);
                    assert!(q.image >= art.cloud_texture_start());
                    assert!(q.image < art.cloud_texture_start() + art.clouds.pictures.len());
                }
            }
        }
    }
    #[test]
    fn study_tiles_share_projected_edges_and_preserve_world_position_on_resize() {
        use super::super::art::study::{Layer, Study};
        let picture = super::Picture {
            pixels: std::sync::Arc::from([0_u8; 4]),
            width: 2002,
            height: 1100,
            opaque_top: 0.0,
        };
        let study = Study {
            camera_origin: 900.0,
            scale: 0.8,
            layers: (0..6)
                .map(|index| Layer {
                    picture: picture.clone(),
                    rect: [-2000.0 + index as f32 * 2000.0, -600.0, 2000.0, 1100.0],
                    travel: 49.28,
                    padding: 1,
                })
                .collect(),
        };
        for tick in 0..1200 {
            let travel = tick as f64 * 0.1;
            for size in [
                iced::Size::new(931., 987.),
                iced::Size::new(1120., 720.),
                iced::Size::new(2560., 1440.),
            ] {
                let quads = super::study_quads(&study, travel, size, 10);
                assert!(quads.first().unwrap().rect.x <= 0.0);
                let last = &quads.last().unwrap().rect;
                assert!(last.x + last.width >= size.width);
                for pair in quads.windows(2) {
                    assert_eq!(pair[0].rect.x + pair[0].rect.width, pair[1].rect.x);
                    assert_eq!(pair[0].rect.y, pair[1].rect.y);
                }
                for q in &quads {
                    assert!(!q.mirrored && q.opacity == 1.0);
                    assert!(
                        q.uv[0] > 0.0 && q.uv[2] < 1.0,
                        "neighbour padding excluded from geometry"
                    );
                }
            }
            let a = super::study_quads(&study, travel, iced::Size::new(931., 987.), 10);
            let b = super::study_quads(&study, travel, iced::Size::new(1120., 720.), 10);
            for q in &a {
                let same = b.iter().find(|other| other.image == q.image).unwrap();
                assert!((same.rect.x - q.rect.x - (1120. - 931.) / 2.0).abs() <= 1.0);
            }
        }
    }
    use super::*;

    #[test]
    fn city_and_country_overlap_opaquely_without_a_blackout_or_resize_reselection() {
        let art = Artwork::load();
        for width in [760.0, 1120.0, 2560.0, 4096.0] {
            let bounds = Size::new(width, 987.0);
            let sample = |d| {
                layout(
                    &art,
                    d,
                    LondonDeparture::at_preview_distance(d),
                    bounds,
                    crate::environment::Weather::default(),
                    0.0,
                )
            };
            let a = sample(140.0);
            let b = sample(140.25);
            assert!(a.iter().any(|q| q.kind == FAR_LAND));
            assert!(a.iter().any(|q| q.kind == MIDDLE_LAND));
            let edge = |quads: &[Quad]| {
                quads
                    .iter()
                    .filter(|q| q.kind == LONDON_BACKDROP)
                    .map(|q| q.rect.x + q.rect.width)
                    .reduce(f32::max)
                    .unwrap()
            };
            assert!((edge(&a) - width * 0.5).abs() < 4.0);
            assert!((edge(&a) - edge(&b) - 112.0 * 0.44 * 0.8 * 0.25).abs() <= 1.0);
            assert!(
                a.iter()
                    .filter(|q| q.kind >= 3 && !matches!(q.kind, PAINTED_CLOUD | CLOUD_CEILING))
                    .all(|q| q.opacity == 1.0)
            );
            assert!(a.iter().all(|q| q.kind != 8));
            assert!(a.len() <= 128);
            assert!(sample(200.0).iter().all(|q| !matches!(
                q.kind,
                LONDON_BACKDROP | STATION_BACKDROP | LONDON_TRACK | LONDON_PLATFORM
            )));
            assert!(
                sample(140.0).iter().find(|q| q.kind == 4).unwrap().rect
                    == moving_train_bounds(bounds, &art.train, 140.0)
            );
        }
    }

    #[test]
    fn clipped_city_and_track_keep_their_source_scale_and_mirror_uvs() {
        let mut q = Quad {
            rect: Rectangle::new(Point::new(10.0, 0.0), Size::new(100.0, 50.0)),
            image: 4,
            kind: LONDON_TRACK,
            mirrored: false,
            variant: 0.0,
            opacity: 1.0,
            uv: [0.2, 0.0, 0.8, 1.0],
        };
        clip_right(&mut q, 60.0);
        assert_eq!(q.rect.width, 50.0);
        assert!((q.uv[2] - 0.5).abs() < 0.0001);
        q.rect.width = 100.0;
        q.uv[2] = 0.8;
        q.mirrored = true;
        clip_right(&mut q, 60.0);
        assert!((q.uv[0] - 0.5).abs() < 0.0001);
        assert_eq!(q.uv[2], 0.8);
    }

    #[test]
    fn railway_scale_contact_and_support_survive_wide_and_tall_crops() {
        let art = Artwork::load();
        let nominal_width = art.train.width as f32 * 121.0 / 343.0 * RAILWAY_SCALE;
        let mut rail_width: Option<f32> = None;
        for size in [
            Size::new(760.0, 600.0),
            Size::new(1120.0, 720.0),
            Size::new(2560.0, 1440.0),
            Size::new(931.0, 987.0),
        ] {
            let train = train_bounds(size, &art.train);
            assert!((train.width - nominal_width).abs() < 2.0);
            assert!(
                (train.width / art.train.width as f32 - train.height / art.train.height as f32)
                    .abs()
                    < 0.002
            );
            let contact = train.y + train.height * 594.0 / 724.0;
            assert!((contact - RailCamera { bounds: size }.rail()).abs() < 1.5);
            assert!(train.x >= 0.0 && train.x + train.width < size.width);
            let quads = layout(
                &art,
                100.0,
                LondonDeparture::at_preview_distance(100.0),
                size,
                crate::environment::Weather::default(),
                0.0,
            );
            let beds: Vec<_> = quads
                .iter()
                .filter(|quad| quad.kind == 3 && quad.uv[1] != quad.uv[3])
                .collect();
            assert!(beds[0].rect.x <= 0.0);
            assert!(beds.last().unwrap().rect.x + beds.last().unwrap().rect.width >= size.width);
            for pair in beds.windows(2) {
                assert_eq!(pair[0].rect.x + pair[0].rect.width, pair[1].rect.x);
            }
            let width = beds[0].rect.width;
            if let Some(previous) = rail_width {
                assert!((width - previous).abs() <= 1.0);
            }
            rail_width = Some(width);
            for bed in beds {
                let bottom = bed.rect.y + bed.rect.height;
                if bottom < size.height {
                    let support = quads
                        .iter()
                        .find(|q| q.kind == 3 && q.rect.x == bed.rect.x && q.uv[1] == q.uv[3])
                        .unwrap();
                    assert_eq!(support.rect.y, bottom);
                    assert_eq!(support.rect.height, size.height - bottom);
                    assert_eq!(support.rect.width, bed.rect.width);
                    assert_eq!(support.mirrored, bed.mirrored);
                }
            }
            assert!(quads.len() < 128);
        }
    }

    #[test]
    fn projected_rail_displacement_matches_mechanism_and_platform_clearance() {
        let art = Artwork::load();
        for size in [
            Size::new(760.0, 600.0),
            Size::new(1120.0, 720.0),
            Size::new(2560.0, 1440.0),
        ] {
            let outside = |distance| {
                layout(
                    &art,
                    distance,
                    LondonDeparture::at_preview_distance(distance),
                    size,
                    crate::environment::Weather::default(),
                    0.0,
                )
            };
            let a = outside(100.0);
            let b = outside(100.25);
            let bed = |quads: &[Quad]| quads.iter().find(|q| q.kind == 3).unwrap().rect;
            let moved = f64::from(bed(&a).x - bed(&b).x);
            assert!((moved - (track_distance(100.25) - track_distance(100.0))).abs() <= 1.0);
            let clear = outside(28.0);
            let train = clear.iter().find(|q| q.kind == 4).unwrap();
            for platform in clear.iter().filter(|q| q.kind == LONDON_PLATFORM) {
                assert!(platform.rect.x + platform.rect.width <= train.rect.x + 2.0);
            }
        }
    }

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
            let horizontal_scale = quad.rect.width / picture.width as f32;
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
        assert!((x(&before, FAR_LAND) - x(&after, FAR_LAND) - 8.0 * 0.8 * 0.92).abs() <= 1.0);
        assert!(
            (x(&before, MIDDLE_LAND) - x(&after, MIDDLE_LAND) - 35.0 * 0.8 * 0.92).abs() <= 1.0
        );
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
        assert_eq!(berth[track].rect.y, (bounds.height * 0.80).floor());
        assert!(berth[platform].rect.y < berth[track].rect.y);
        assert!(berth[platform].rect.x <= 0.0);
        assert!(berth[platform].rect.x + berth[platform].rect.width >= bounds.width);

        let throat = outside(40.0);
        assert!(throat.iter().any(|quad| quad.kind == LONDON_TRACK));
        assert!(throat.iter().all(|quad| quad.kind != LONDON_PLATFORM));
        assert!(outside(200.0).iter().all(|quad| !matches!(
            quad.kind,
            LONDON_BACKDROP | STATION_BACKDROP | LONDON_TRACK | LONDON_PLATFORM
        )));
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
        for distance in [0.0, 10.0, 20.0, 30.0, 35.0] {
            if let Some(q) = station(distance, 1920.0) {
                assert_eq!(q.opacity, 1.0);
                assert_eq!(q.variant, 0.0);
            }
        }
        let moved = f64::from(berth.rect.x - departure.rect.x);
        assert!(
            (moved - TRACK_PIXELS_PER_UNIT * LONDON_SHED_SPEED * f64::from(RAILWAY_SCALE)).abs()
                <= 1.0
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
