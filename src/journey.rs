//! A monotonic journey clock, independent of rendering and task completion.
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Travelling,
    Decision,
    Break,
    AtStation,
}

pub struct Journey {
    pub phase: Phase,
    pub minutes: u32,
    pub remaining: Duration,
    pub total: Duration,
    deadline: Option<Instant>,
    committed_minutes: u32,
    progress: crate::route::Progress,
}
impl Default for Journey {
    fn default() -> Self {
        Self {
            phase: Phase::Ready,
            minutes: 25,
            remaining: Duration::from_secs(1500),
            total: Duration::from_secs(1500),
            deadline: None,
            committed_minutes: 25,
            progress: crate::route::Progress::new(Duration::from_secs(1500)),
        }
    }
}
impl Journey {
    pub fn progress(&self) -> f32 {
        self.progress.position()
    }
    pub fn running(&self) -> bool {
        self.deadline.is_some()
    }
    pub fn stopped(&self) -> bool {
        matches!(
            self.phase,
            Phase::Decision | Phase::Break | Phase::AtStation
        )
    }
    pub fn scenery_pace(&self, now: Instant) -> f64 {
        if self.phase != Phase::Travelling {
            return 1.0;
        }
        let cruise = if self.committed_minutes >= 50 {
            0.65
        } else {
            1.0
        };
        let braking = self.deadline.map_or(1.0, |deadline| {
            (deadline.saturating_duration_since(now).as_secs_f64() / 5.0).min(1.0)
        });
        cruise * braking
    }
    pub fn configure(&mut self, minutes: u32) {
        self.minutes = minutes.clamp(1, 240);
        if self.phase == Phase::Ready {
            self.remaining = Duration::from_secs(self.minutes as u64 * 60);
            self.total = self.remaining;
            self.progress = crate::route::Progress::new(self.remaining);
        }
    }
    /// An explicit passenger revision, never caused by frame timing or task completion.
    pub fn revise_estimate(&mut self, minutes: i32, now: Instant) {
        self.tick(now);
        if self.phase == Phase::Travelling {
            let seconds =
                (self.remaining.as_secs() as i64 + i64::from(minutes) * 60).clamp(60, 14400) as u64;
            self.remaining = Duration::from_secs(seconds);
            self.total = self.total.max(self.remaining);
            self.progress.retime(self.remaining);
            if self.running() {
                self.deadline = Some(now + self.remaining);
            }
        } else if self.phase != Phase::Break {
            self.configure((self.minutes as i32 + minutes).clamp(1, 240) as u32);
        }
    }
    pub fn depart(&mut self, now: Instant) {
        if matches!(
            self.phase,
            Phase::Ready | Phase::Decision | Phase::AtStation
        ) {
            self.phase = Phase::Travelling;
            self.committed_minutes = self.minutes;
            self.remaining = Duration::from_secs(self.minutes as u64 * 60);
            self.total = self.remaining;
            self.deadline = Some(now + self.remaining);
            self.progress = crate::route::Progress::new(self.remaining);
        }
    }
    pub fn stop(&mut self, now: Instant) {
        if self.phase == Phase::Decision {
            self.phase = Phase::Break;
            self.remaining = Duration::from_secs(300);
            self.total = self.remaining;
            self.deadline = Some(now + self.remaining);
        }
    }
    pub fn tick(&mut self, now: Instant) {
        if let Some(deadline) = self.deadline {
            self.remaining = deadline.saturating_duration_since(now);
            if self.phase == Phase::Travelling {
                self.progress.advance(self.remaining);
            }
            if self.remaining.is_zero() {
                self.deadline = None;
                self.phase = match self.phase {
                    Phase::Travelling => Phase::Decision,
                    _ => Phase::AtStation,
                };
            }
        }
    }
    pub fn toggle_pause(&mut self, now: Instant) {
        let was_running = self.running();
        self.tick(now);
        if matches!(self.phase, Phase::Travelling | Phase::Break) {
            self.deadline = if was_running {
                None
            } else {
                Some(now + self.remaining)
            };
        }
    }
    pub fn reset(&mut self) {
        let minutes = self.minutes;
        *self = Self::default();
        self.configure(minutes);
    }
    pub fn display(&self) -> String {
        let seconds = self.remaining.as_secs() + u64::from(self.remaining.subsec_nanos() != 0);
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estimate_revisions_change_only_the_explicitly_selected_clock() {
        let now = Instant::now();
        let mut j = Journey::default();
        j.depart(now);
        j.revise_estimate(5, now + Duration::from_secs(10));
        assert_eq!(j.remaining.as_secs(), 1790);
        j.toggle_pause(now + Duration::from_secs(10));
        j.revise_estimate(-5, now + Duration::from_secs(100));
        assert_eq!(j.remaining.as_secs(), 1490);
        assert!(!j.running());
        j.revise_estimate(-999, now);
        assert_eq!(j.remaining.as_secs(), 60);
        j.revise_estimate(999, now);
        assert_eq!(j.remaining.as_secs(), 14400);
    }
    #[test]
    fn delayed_frames_arrive_once_without_forcing_a_break() {
        let now = Instant::now();
        let mut j = Journey::default();
        j.configure(1);
        j.depart(now);
        j.tick(now + Duration::from_secs(80));
        assert_eq!(j.phase, Phase::Decision);
        assert!(j.stopped());
        j.depart(now + Duration::from_secs(80));
        assert_eq!(j.phase, Phase::Travelling);
        assert_eq!(j.remaining.as_secs(), 60);
    }
    #[test]
    fn pause_and_configuration_preserve_the_committed_leg() {
        let now = Instant::now();
        let mut j = Journey::default();
        j.depart(now);
        j.toggle_pause(now + Duration::from_secs(10));
        j.configure(45);
        j.tick(now + Duration::from_secs(100));
        assert_eq!(j.remaining.as_secs(), 1490);
        j.toggle_pause(now + Duration::from_secs(100));
        j.tick(now + Duration::from_secs(101));
        assert_eq!(j.remaining.as_secs(), 1489);
    }
    #[test]
    fn stopping_counts_a_break_then_waits_for_departure() {
        let now = Instant::now();
        let mut j = Journey::default();
        j.configure(1);
        j.depart(now);
        j.tick(now + Duration::from_secs(60));
        j.stop(now + Duration::from_secs(60));
        assert!(j.stopped());
        j.tick(now + Duration::from_secs(360));
        assert_eq!(j.phase, Phase::AtStation);
        assert!(!j.running());
        j.depart(now + Duration::from_secs(400));
        assert!(!j.stopped());
    }
    #[test]
    fn countdown_rounds_up_and_pause_at_deadline_does_not_resurrect_leg() {
        let now = Instant::now();
        let mut j = Journey::default();
        j.configure(0);
        j.depart(now);
        j.tick(now + Duration::from_millis(59900));
        assert_eq!(j.display(), "00:01");
        j.toggle_pause(now + Duration::from_secs(60));
        assert_eq!(j.phase, Phase::Decision);
        assert!(!j.running());
        j.configure(999);
        assert_eq!(j.minutes, 240);
    }
}
