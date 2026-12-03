//! Decorative journey rhythm; never changes focus time or world time.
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
    // Smooth route sections, continuous at boundaries. Express is explicit opt-in.
    let rise = (0.5 - (distance / 150.0).cos() * 0.5).powi(4);
    match style {
        MotionStyle::Calm => base * 0.45,
        MotionStyle::Rolling => base * (1.0 + 0.55 * rise),
        MotionStyle::Express => base * (1.65 + 0.95 * rise),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
