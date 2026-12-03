//! Development world clock. It never changes focus deadlines or travelled distance.
use std::time::Instant;

pub struct Daylight {
    pub hour: f64,
    pub rate: f64,
    pub days: i64,
    last_tick: Instant,
}
impl Daylight {
    pub fn new(hour: f64, now: Instant) -> Self {
        Self {
            hour: hour.rem_euclid(24.0),
            rate: 0.0,
            days: 0,
            last_tick: now,
        }
    }
    pub fn tick(&mut self, now: Instant) {
        if now < self.last_tick {
            return;
        }
        let seconds = now.saturating_duration_since(self.last_tick).as_secs_f64();
        let total = self.hour + seconds * self.rate / 3600.0;
        self.days += (total / 24.0).floor() as i64;
        self.hour = total.rem_euclid(24.0);
        self.last_tick = now;
    }
    pub fn set_rate(&mut self, rate: f64, now: Instant) {
        self.tick(now);
        self.rate = rate.clamp(0.0, 3600.0);
    }
    pub fn scrub(&mut self, hour: f64, now: Instant) {
        self.hour = hour.rem_euclid(24.0);
        self.last_tick = now;
    }
    pub fn display(&self) -> String {
        let minutes = (self.hour * 60.0).floor() as u32;
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn acceleration_wraps_midnight_and_rate_changes_do_not_jump() {
        let now = Instant::now();
        let mut day = Daylight::new(23.0, now);
        day.set_rate(3600.0, now);
        day.tick(now + Duration::from_secs(2));
        assert_eq!(day.hour, 1.0);
        assert_eq!(day.days, 1);
        day.set_rate(0.0, now + Duration::from_secs(2));
        day.tick(now + Duration::from_secs(100));
        assert_eq!(day.hour, 1.0);
        day.set_rate(60.0, now + Duration::from_secs(100));
        day.tick(now + Duration::from_secs(160));
        assert_eq!(day.hour, 2.0);
    }
    #[test]
    fn scrubbing_keeps_selected_rate_without_accumulating_old_time() {
        let now = Instant::now();
        let mut day = Daylight::new(12.0, now);
        day.set_rate(3600.0, now);
        day.scrub(24.0, now + Duration::from_secs(50));
        assert_eq!(day.display(), "00:00");
        day.tick(now + Duration::from_secs(51));
        assert_eq!(day.display(), "01:00");
    }
}
