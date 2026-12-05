//! World weather and location anchors are independent of authored journey distances.
pub mod astronomy;
pub mod provider;
use chrono::{DateTime, NaiveDate, Utc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    #[default]
    Preview,
    London,
    Rome,
}
impl Anchor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preview => "Fictional daylight",
            Self::London => "England ↔ London",
            Self::Rome => "Italy ↔ Rome",
        }
    }
    pub fn coordinates(self) -> Option<(f64, f64)> {
        match self {
            Self::Preview => None,
            Self::London => Some((51.5074, -0.1278)),
            Self::Rome => Some((41.9028, 12.4964)),
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Preview => Self::London,
            Self::London => Self::Rome,
            Self::Rome => Self::Preview,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Weather {
    pub cloud: f32,
    pub rain: f32,
    pub wind: f32,
}
impl Default for Weather {
    fn default() -> Self {
        Self {
            cloud: 0.35,
            rain: 0.,
            wind: 3.,
        }
    }
}
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub weather: Weather,
    pub observed: String,
    pub code: u32,
}
pub struct Environment {
    pub cloud_travel: f64,
    pub live: bool,
    pub anchor: Anchor,
    pub weather: Weather,
    pub target: Weather,
    pub loading: bool,
    pub snapshot: Option<Snapshot>,
    pub error: Option<String>,
    pub date: NaiveDate,
    pub preset: usize,
    pub revision: u64,
    last_refresh: Option<Instant>,
}
impl Environment {
    pub fn new(anchor: Anchor) -> Self {
        Self {
            live: anchor != Anchor::Preview,
            anchor,
            cloud_travel: 0.0,
            weather: Weather::default(),
            target: Weather::default(),
            loading: false,
            snapshot: None,
            error: None,
            date: local_date(anchor),
            preset: 0,
            revision: 0,
            last_refresh: None,
        }
    }
    pub fn settled(&self) -> bool {
        (self.target.cloud - self.weather.cloud).abs() < 0.002
            && (self.target.rain - self.weather.rain).abs() < 0.002
            && (self.target.wind - self.weather.wind).abs() < 0.02
    }
    pub fn tick(&mut self, delta: f32, move_clouds: bool) {
        if move_clouds {
            self.cloud_travel += f64::from(delta) * (1.5 + f64::from(self.weather.wind) * 0.25);
        }
        let t = (delta * 0.25).clamp(0., 1.);
        self.weather.cloud += (self.target.cloud - self.weather.cloud) * t;
        self.weather.rain += (self.target.rain - self.weather.rain) * t;
        self.weather.wind += (self.target.wind - self.weather.wind) * t;
    }
    pub fn select(&mut self, anchor: Anchor) {
        self.live = anchor != Anchor::Preview;
        self.date = local_date(anchor);
        self.anchor = anchor;
        self.snapshot = None;
        self.error = None;
        self.loading = false;
        self.last_refresh = None;
        self.revision += 1;
        self.preset = 0;
        self.target = Weather::default();
    }
    pub fn begin_refresh(&mut self) -> Option<(Anchor, u64)> {
        if self.anchor == Anchor::Preview || self.loading {
            return None;
        }
        self.loading = true;
        self.live = true;
        Some((self.anchor, self.revision))
    }
    pub fn apply(&mut self, anchor: Anchor, revision: u64, result: Result<Snapshot, String>) {
        if anchor != self.anchor || revision != self.revision {
            return;
        }
        self.loading = false;
        self.last_refresh = Some(Instant::now());
        match result {
            Ok(snapshot) => {
                self.target = snapshot.weather;
                self.snapshot = Some(snapshot);
                self.error = None;
                self.preset = 0;
            }
            Err(error) => self.error = Some(error),
        }
    }
    pub fn due(&self) -> bool {
        self.last_refresh
            .is_none_or(|t| t.elapsed() > Duration::from_secs(900))
    }
    pub fn cycle_preset(&mut self) {
        self.live = false;
        self.revision += 1;
        self.loading = false;
        self.snapshot = None;
        self.error = None;
        self.preset = (self.preset + 1) % 4;
        self.last_refresh = Some(Instant::now());
        self.target = match self.preset {
            0 => Weather::default(),
            1 => Weather {
                cloud: 0.12,
                rain: 0.,
                wind: 2.,
            },
            2 => Weather {
                cloud: 0.90,
                rain: 0.,
                wind: 5.,
            },
            _ => Weather {
                cloud: 0.98,
                rain: 0.7,
                wind: 9.,
            },
        };
    }
    pub fn sky(&self, hour: f64, days: i64) -> astronomy::Sky {
        let date = self.date + chrono::Duration::days(days);
        match self.anchor.coordinates() {
            Some((lat, lon)) => astronomy::sky(lat, lon, date, hour, self.anchor == Anchor::Rome),
            None => astronomy::preview(hour),
        }
    }
    pub fn local_hour(&self) -> f64 {
        let now = utc_now();
        let offset = if self.anchor == Anchor::Preview {
            0.
        } else {
            astronomy::utc_offset(now.date_naive(), self.anchor == Anchor::Rome)
        };
        ((now.timestamp().rem_euclid(86400) as f64) / 3600. + offset).rem_euclid(24.)
    }
    pub fn status(&self) -> String {
        if self.loading {
            return "Fetching Open-Meteo…".into();
        }
        if self.error.is_some() {
            return if self.snapshot.is_some() {
                "Weather stale · refresh failed".into()
            } else {
                "Offline weather · refresh failed".into()
            };
        }
        match &self.snapshot {
            Some(s) => format!("Open-Meteo · {} UTC · code {}", s.observed, s.code),
            None => [
                "Offline weather preview",
                "Preview: clear",
                "Preview: overcast",
                "Preview: rain",
            ][self.preset]
                .into(),
        }
    }
}
fn local_date(anchor: Anchor) -> NaiveDate {
    let now = utc_now();
    let offset = if anchor == Anchor::Preview {
        0.
    } else {
        astronomy::utc_offset(now.date_naive(), anchor == Anchor::Rome)
    };
    (now + chrono::Duration::hours(offset as i64)).date_naive()
}
fn utc_now() -> DateTime<Utc> {
    DateTime::from_timestamp(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64,
        0,
    )
    .expect("current timestamp")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_city_responses_cannot_override_preview_or_another_country() {
        let mut e = Environment::new(Anchor::London);
        let (_, r) = e.begin_refresh().unwrap();
        e.select(Anchor::Rome);
        e.apply(
            Anchor::London,
            r,
            Ok(Snapshot {
                weather: Weather::default(),
                observed: "test".into(),
                code: 0,
            }),
        );
        assert!(e.snapshot.is_none());
        e.cycle_preset();
        assert_eq!(e.preset, 1);
    }
    #[test]
    fn weather_blends_instead_of_snapping() {
        let mut e = Environment::new(Anchor::Preview);
        e.cycle_preset();
        let before = e.weather.cloud;
        e.tick(0.1, true);
        assert!(e.weather.cloud < before && e.weather.cloud > e.target.cloud);
    }
}
pub mod clouds;
