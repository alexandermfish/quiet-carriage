//! Decorative journey rhythm; never changes focus time or world time.
pub const PACES: [f64; 3] = [1.2, 2.4, 3.2];

/// Gentle camera-relative drift, driven by integrated travel so stops hold it.
pub fn train_offset(distance: f64) -> f32 {
    let phase = distance * std::f64::consts::TAU;
    (20.0 * (phase / 240.0).sin() + 4.0 * (phase / 630.0).sin()) as f32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionStyle {
    Calm,
    Rolling,
    Express,
}
impl MotionStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Calm => Self::Rolling,
            Self::Rolling => Self::Express,
            Self::Express => Self::Calm,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Calm => "Feel · calm",
            Self::Rolling => "Feel · rolling",
            Self::Express => "Feel · express",
        }
    }
}
pub fn target(style: MotionStyle, distance: f64, base: f64) -> f64 {
    // Smooth route sections, continuous at boundaries. Startup selects the feel.
    let rise = (0.5 - (distance / 150.0).cos() * 0.5).powi(4);
    match style {
        MotionStyle::Calm => base * 0.45,
        MotionStyle::Rolling => base * (1.0 + 0.55 * rise),
        MotionStyle::Express => base * (1.65 + 0.95 * rise),
    }
}

/// A four-second scenic brake, distinct from the immediate reduced-motion pause.
#[derive(Default)]
pub struct ScenicStop {
    requested: bool,
    from_speed: f64,
    elapsed: f64,
}

impl ScenicStop {
    pub fn toggle(&mut self, speed: f64) {
        self.requested = !self.requested;
        self.from_speed = speed;
        self.elapsed = 0.0;
    }

    pub fn requested(&self) -> bool {
        self.requested
    }

    pub fn held(&self) -> bool {
        self.requested && (self.elapsed >= 4.0 || self.from_speed == 0.0)
    }

    pub fn advance(&mut self, current: f64, target: f64, delta: f64) -> f64 {
        if self.requested {
            self.elapsed = (self.elapsed + delta).min(4.0);
            let t = self.elapsed / 4.0;
            self.from_speed * (1.0 - t * t * (3.0 - 2.0 * t))
        } else {
            current + (target - current) * (delta * 0.8).min(1.0)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_drift_is_noticeable_smooth_and_holds_with_travel() {
        assert_eq!(train_offset(0.0), 0.0);
        assert!(train_offset(60.0) > 20.0);
        assert!(train_offset(180.0) < -15.0);
        for i in 0..10000 {
            let d = i as f64 * 0.1;
            assert!(train_offset(d).abs() <= 24.0);
            assert!((train_offset(d + 0.05) - train_offset(d)).abs() < 0.029);
        }
    }
    #[test]
    fn scenic_braking_reaches_standstill_and_resume_accelerates_from_it() {
        let mut stop = ScenicStop::default();
        stop.toggle(3.0);
        let mut speed = 3.0;
        for _ in 0..40 {
            let previous = speed;
            speed = stop.advance(speed, 6.0, 0.1);
            assert!(speed >= 0.0 && speed <= previous);
        }
        assert!(stop.held());
        assert_eq!(speed, 0.0);
        stop.toggle(speed);
        speed = stop.advance(speed, 3.0, 0.1);
        assert!(speed > 0.0 && speed < 0.3);
    }
    #[test]
    fn rhythms_are_bounded_and_do_not_jump_at_route_boundaries() {
        for style in [
            MotionStyle::Calm,
            MotionStyle::Rolling,
            MotionStyle::Express,
        ] {
            for i in 0..10000 {
                let d = i as f64;
                let a = target(style, d, 2.);
                assert!((0.9..=5.21).contains(&a));
                assert!((a - target(style, d + 0.01, 2.)).abs() < 0.001);
            }
        }
    }
}
