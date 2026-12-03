//! Immutable integration boundary. No UI toolkit, network client or application state.
pub use crate::environment::{Weather, astronomy::Sky};

const CITY_START: f64 = 28.0;
const CITY_DURATION: f64 = 30.0;
const FADE_DURATION: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
pub struct LondonDeparture {
    city_seconds: f64,
}

impl LondonDeparture {
    pub fn at_preview_distance(distance: f64) -> Self {
        Self {
            city_seconds: ((distance - CITY_START) / 2.0)
                .clamp(0.0, CITY_DURATION + 2.0 * FADE_DURATION),
        }
    }

    pub fn advance(&mut self, before: f64, after: f64, seconds: f64) {
        if after <= CITY_START {
            return;
        }
        let city_fraction = if before < CITY_START {
            (after - CITY_START) / (after - before)
        } else {
            1.0
        };
        self.city_seconds = (self.city_seconds + seconds * city_fraction)
            .min(CITY_DURATION + 2.0 * FADE_DURATION);
    }

    pub fn countryside(self) -> bool {
        self.city_seconds >= CITY_DURATION + FADE_DURATION
    }

    pub fn fade(self) -> f32 {
        let fade_elapsed = (self.city_seconds - CITY_DURATION) / FADE_DURATION;
        let t = (1.0 - (fade_elapsed - 1.0).abs()).clamp(0.0, 1.0) as f32;
        t * t * (3.0 - 2.0 * t)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SceneFrame {
    pub distance: f64,
    pub london: LondonDeparture,
    pub hour: f64,
    pub sky: Sky,
    pub weather: Weather,
    pub cloud_distance: f64,
    pub speed: f32,
    pub shading: u32,
    pub rays: bool,
}
