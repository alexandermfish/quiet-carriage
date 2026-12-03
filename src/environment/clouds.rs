//! A small deterministic cloud field: geometry is generated, not a painted panorama.
#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub variant: f32,
    pub opacity: f32,
}
pub fn field(cover: f32, distance: f64, screen: [f32; 2]) -> Vec<Cloud> {
    let coverage = 2.0 + cover.clamp(0., 1.) * 7.0;
    let period = f64::from(screen[0]) * 2.2;
    let first = (distance / period).floor() as u64;
    let mut result = Vec::new();
    for cycle in first..=first + 1 {
        for i in 0..9u32 {
            let key = (cycle
                .wrapping_mul(7919)
                .wrapping_add(u64::from(i) * 73 + 19)
                % 1009) as f32
                / 1009.;
            let width = screen[0] * (0.23 + key * 0.25 + cover * 0.10);
            let height = width * (0.32 + key * 0.25);
            let opacity = (coverage - i as f32).clamp(0., 1.);
            let slot = (i as f64 * 0.618_034).fract() * period;
            let x = (cycle as f64 * period + slot - distance) as f32 - width;
            let y = screen[1] * (0.24 + ((i * 37 + 11) % 79) as f32 / 79. * 0.18) - height * 0.20;
            if x + width > 0. && x < screen[0] && opacity > 0.001 {
                result.push(Cloud {
                    x,
                    y,
                    width,
                    height,
                    opacity,
                    variant: key,
                });
            }
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_is_deterministic_and_bounded() {
        let a = field(1., 100., [931., 987.]);
        let b = field(1., 100., [931., 987.]);
        assert_eq!(a.len(), b.len());
        assert!(a.len() <= 18);
        for (a, b) in a.iter().zip(b) {
            assert_eq!(a.x, b.x);
            assert!(a.width > 0. && a.height > 0.);
        }
    }
}
