//! Focus-leg progress and finite scenic lifetimes, without renderer or wall-clock access.
use std::time::Duration;
pub mod network;

#[derive(Debug, Clone, Copy)]
pub struct Progress {
    position: f64,
    remaining: Duration,
}

impl Progress {
    pub fn new(remaining: Duration) -> Self {
        Self {
            position: 0.0,
            remaining,
        }
    }

    pub fn position(self) -> f32 {
        self.position as f32
    }

    /// Consume a portion of the still-untravelled leg, preserving prior progress.
    pub fn advance(&mut self, remaining: Duration) {
        if remaining < self.remaining && !self.remaining.is_zero() {
            self.position += (1.0 - self.position)
                * (1.0 - remaining.as_secs_f64() / self.remaining.as_secs_f64());
        }
        self.remaining = remaining;
    }

    /// Changing the estimate changes only the time assigned to the remaining portion.
    pub fn retime(&mut self, remaining: Duration) {
        self.remaining = remaining;
    }
}

/// Timing foundation for one already-selected scenic event; art/selection are separate.
pub struct ScenicEvent {
    elapsed: Duration,
}

impl ScenicEvent {
    pub const LIFESPAN: Duration = Duration::from_secs(300);

    pub fn plan(available_before_approach: Duration) -> Option<Self> {
        (available_before_approach >= Self::LIFESPAN).then_some(Self {
            elapsed: Duration::ZERO,
        })
    }

    pub fn advance(&mut self, presentation_delta: Duration, moving: bool) {
        if moving {
            self.elapsed = self
                .elapsed
                .saturating_add(presentation_delta)
                .min(Self::LIFESPAN);
        }
    }

    pub fn finished(&self) -> bool {
        self.elapsed == Self::LIFESPAN
    }

    pub fn fraction(&self) -> f32 {
        self.elapsed.as_secs_f32() / Self::LIFESPAN.as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revisions_preserve_position_and_only_retime_the_remaining_route() {
        let mut progress = Progress::new(Duration::from_secs(1500));
        progress.advance(Duration::from_secs(750));
        assert_eq!(progress.position(), 0.5);
        progress.retime(Duration::from_secs(1500));
        assert_eq!(progress.position(), 0.5);
        progress.advance(Duration::from_secs(750));
        assert_eq!(progress.position(), 0.75);
        progress.retime(Duration::from_secs(60));
        assert_eq!(progress.position(), 0.75);
        progress.advance(Duration::ZERO);
        assert_eq!(progress.position(), 1.0);
    }

    #[test]
    fn event_holds_for_a_full_five_minutes_and_never_restarts() {
        assert!(ScenicEvent::plan(Duration::from_secs(299)).is_none());
        let mut event = ScenicEvent::plan(Duration::from_secs(300)).unwrap();
        event.advance(Duration::from_secs(149), true);
        event.advance(Duration::from_secs(600), false);
        assert!(!event.finished());
        assert!(event.fraction() < 0.5);
        event.advance(Duration::from_secs(150), true);
        assert!(!event.finished());
        event.advance(Duration::from_secs(1), true);
        assert!(event.finished());
        event.advance(Duration::from_secs(500), true);
        assert_eq!(event.fraction(), 1.0);
    }
}
