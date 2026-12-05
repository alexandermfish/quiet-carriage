//! Immutable integration boundary. No UI toolkit, network client or application state.
pub use crate::environment::{Weather, astronomy::Sky};

const CITY_START: f64 = 28.0;
const CITY_DURATION: f64 = 30.0;

#[derive(Debug, Clone, Copy)]
pub struct LondonDeparture {
    city_seconds: f64,
    exit_distance: Option<f64>,
}

impl LondonDeparture {
    pub fn at_preview_distance(distance: f64) -> Self {
        Self {
            city_seconds: ((distance - CITY_START) / 2.0).clamp(0.0, CITY_DURATION),
            exit_distance: (distance >= CITY_START + CITY_DURATION * 2.0)
                .then_some(CITY_START + CITY_DURATION * 2.0),
        }
    }

    pub fn advance(&mut self, before: f64, after: f64, seconds: f64) {
        if after <= CITY_START || after <= before || seconds <= 0.0 {
            return;
        }
        let city_fraction = if before < CITY_START {
            (after - CITY_START) / (after - before)
        } else {
            1.0
        };
        let elapsed = seconds * city_fraction;
        if self.exit_distance.is_none() && self.city_seconds + elapsed >= CITY_DURATION {
            let fraction = (CITY_DURATION - self.city_seconds) / elapsed;
            let start = before.max(CITY_START);
            self.exit_distance = Some(start + (after - start) * fraction);
        }
        self.city_seconds = (self.city_seconds + elapsed).min(CITY_DURATION);
    }

    pub fn city_exit_started(self) -> bool {
        self.exit_distance.is_some()
    }

    pub fn exit_distance(self) -> Option<f64> {
        self.exit_distance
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn city_exit_is_a_consumed_world_position_not_a_wall_clock_cut() {
        let mut departure = LondonDeparture::at_preview_distance(28.0);
        departure.advance(28.0, 88.0, 29.0);
        assert_eq!(departure.exit_distance(), None);
        departure.advance(88.0, 88.0, 500.0);
        assert_eq!(departure.exit_distance(), None);
        departure.advance(88.0, 96.0, 2.0);
        assert_eq!(departure.exit_distance(), Some(92.0));
        departure.advance(96.0, 200.0, 40.0);
        assert_eq!(departure.exit_distance(), Some(92.0));
    }
}
