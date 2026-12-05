//! Pure rail-relative painted-layer placement. No wall clock, mutable RNG, file IO or GPU.

pub const MAX_MIDDLE_LAYERS: usize = 8;
pub const MAX_MIDDLE_QUADS: usize = 64;
pub const SUPPORTED_WIDTH: f32 = 4096.0;
pub const BACKGROUND_SCALE: f32 = 0.92;

#[derive(Clone, Debug)]
pub struct Placement {
    pub id: String,
    pub x: f64,
    pub top: f32,
    pub scale: f32,
}

#[derive(Clone, Debug)]
pub enum Mode {
    Loop,
    Overlap { step: f32, alternating: bool },
    SeamCover(SeamCover),
    Finite(Vec<Placement>),
}

/// Generic compatible join dressing, not a geographically unique scenic event.
#[derive(Clone, Debug)]
pub struct SeamCover {
    pub step: f32,
    pub seed: u64,
    pub variants: u32,
    pub variant: u32,
    pub density: f32,
}

fn mix(mut key: u64) -> u64 {
    key = key.wrapping_add(0x9e3779b97f4a7c15);
    key = (key ^ (key >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    key = (key ^ (key >> 27)).wrapping_mul(0x94d049bb133111eb);
    key ^ (key >> 31)
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub width: f32,
    pub height: f32,
    pub top: f32,
    pub travel: f64,
    pub mode: Mode,
}

#[derive(Debug, PartialEq)]
pub struct Visible<'a> {
    pub id: Option<&'a str>,
    pub rect: [f32; 4],
}

impl Layer {
    pub fn validate(&self) -> Result<(), String> {
        if !self.width.is_finite()
            || !(if matches!(self.mode, Mode::SeamCover(_)) {
                64.0
            } else {
                256.0
            }..=16384.0)
                .contains(&self.width)
            || !self.height.is_finite()
            || !(1.0..=6144.0).contains(&self.height)
            || !self.top.is_finite()
            || self.top.abs() > 6144.0
            || !self.travel.is_finite()
            || !(0.0..=112.0).contains(&self.travel)
        {
            return Err("unsupported layer geometry/travel".into());
        }
        match &self.mode {
            Mode::Overlap { step, .. }
                if !step.is_finite() || !(self.width * 0.5..=self.width).contains(step) =>
            {
                return Err("overlap step must be between half and full logical width".into());
            }
            Mode::SeamCover(c)
                if !c.step.is_finite()
                    || c.step < 128.0
                    || c.step > 16384.0
                    || !(1..=8).contains(&c.variants)
                    || c.variant >= c.variants
                    || !c.density.is_finite()
                    || !(0.0..=1.0).contains(&c.density) =>
            {
                return Err("invalid seam-cover spacing, variants or density".into());
            }
            _ => {}
        }
        if let Mode::Finite(placements) = &self.mode {
            if placements.is_empty() || placements.len() > 16 {
                return Err("finite layer needs 1–16 placements".into());
            }
            let mut ids = std::collections::BTreeSet::new();
            for p in placements {
                if p.id.is_empty()
                    || !ids.insert(&p.id)
                    || !p.x.is_finite()
                    || p.x.abs() > 1e9
                    || !p.top.is_finite()
                    || p.top.abs() > 6144.0
                    || !p.scale.is_finite()
                    || p.scale <= 0.0
                    || !(1.0..=16384.0).contains(&(self.width * p.scale))
                    || !(1.0..=6144.0).contains(&(self.height * p.scale))
                {
                    return Err("invalid/duplicate finite placement or scaled geometry".into());
                }
            }
        }
        Ok(())
    }

    pub fn maximum_quads(&self) -> usize {
        match &self.mode {
            Mode::Loop => {
                (SUPPORTED_WIDTH / BACKGROUND_SCALE / self.width.round()).ceil() as usize + 1
            }
            Mode::Finite(placements) => placements.len(),
            Mode::Overlap { step, .. } => {
                ((SUPPORTED_WIDTH / BACKGROUND_SCALE + self.width) / step).ceil() as usize + 1
            }
            Mode::SeamCover(c) => {
                ((SUPPORTED_WIDTH / BACKGROUND_SCALE + self.width * 1.1) / c.step).ceil() as usize
                    + 1
            }
        }
    }

    /// World x=0 stays at the viewport centre before decorative displacement.
    /// Finite placements are culled, never modulo-wrapped or reselected.
    pub fn visible(&self, distance: f64, viewport: f32, rail: f32) -> Vec<Visible<'_>> {
        let displacement = distance * self.travel - f64::from(viewport) * 0.5;
        match &self.mode {
            Mode::Loop => {
                let width = self.width.round().max(1.0);
                let height = (width * self.height / self.width).round().max(1.0);
                let offset = displacement.rem_euclid(f64::from(width)).floor() as f32;
                (0..=(viewport / width).ceil() as usize)
                    .map(|i| Visible {
                        id: None,
                        rect: [
                            i as f32 * width - offset,
                            (rail + self.top).floor(),
                            width,
                            height,
                        ],
                    })
                    .collect()
            }
            Mode::Overlap { step, alternating } => {
                let first =
                    ((displacement - f64::from(self.width)) / f64::from(*step)).floor() as i64;
                let last = ((displacement + f64::from(viewport)) / f64::from(*step)).ceil() as i64;
                let mut pieces: Vec<_> = (first..=last)
                    .filter_map(|i| {
                        let x = (i as f64 * f64::from(*step) - displacement).floor() as f32;
                        (x + self.width > 0.0 && x < viewport).then_some((
                            i,
                            Visible {
                                id: None,
                                rect: [x, (rail + self.top).floor(), self.width, self.height],
                            },
                        ))
                    })
                    .collect();
                // Absolute tile parity survives a wrap/crop. Never key order to the
                // first visible tile, which would pop overlapping neighbours.
                if *alternating {
                    pieces.sort_by_key(|(i, _)| i.rem_euclid(2));
                }
                pieces.into_iter().map(|(_, p)| p).collect()
            }
            Mode::SeamCover(c) => {
                let radius = f64::from(self.width * 0.55);
                let first = ((displacement - radius) / f64::from(c.step)).floor() as i64;
                let last = ((displacement + f64::from(viewport) + radius) / f64::from(c.step))
                    .ceil() as i64;
                (first..=last)
                    .filter_map(|i| {
                        let key = mix(c.seed ^ (i as u64));
                        if key % u64::from(c.variants) != u64::from(c.variant)
                            || (mix(key) as f64 / u64::MAX as f64) >= f64::from(c.density)
                        {
                            return None;
                        }
                        let scale = 0.9 + (mix(key ^ 17) % 2001) as f32 / 10000.0;
                        let width = self.width * scale;
                        let height = self.height * scale;
                        // All variants stay centred on the same geographic seam and
                        // keep their authored bottom contact as uniform scale varies.
                        let x =
                            (i as f64 * f64::from(c.step) - displacement - f64::from(width) * 0.5)
                                .floor() as f32;
                        (x + width > 0.0 && x < viewport).then_some(Visible {
                            id: None,
                            rect: [
                                x,
                                (rail + self.top + self.height - height).floor(),
                                width,
                                height,
                            ],
                        })
                    })
                    .collect()
            }
            Mode::Finite(placements) => placements
                .iter()
                .filter_map(|p| {
                    let x = (p.x - displacement) as f32;
                    let width = self.width * p.scale;
                    if x + width <= 0.0 || x >= viewport {
                        return None;
                    }
                    Some(Visible {
                        id: Some(&p.id),
                        rect: [
                            x.floor(),
                            (rail + p.top).floor(),
                            width,
                            self.height * p.scale,
                        ],
                    })
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finite() -> Layer {
        Layer {
            width: 800.0,
            height: 400.0,
            top: -300.0,
            travel: 4.0,
            mode: Mode::Finite(vec![
                Placement {
                    id: "field-a".into(),
                    x: -300.0,
                    top: -300.0,
                    scale: 1.0,
                },
                Placement {
                    id: "field-b".into(),
                    x: 200.0,
                    top: -260.0,
                    scale: 1.0,
                },
                Placement {
                    id: "landmark".into(),
                    x: 700.0,
                    top: -280.0,
                    scale: 0.5,
                },
            ]),
        }
    }

    #[test]
    fn finite_pieces_overlap_in_authored_order_and_never_wrap() {
        let layer = finite();
        layer.validate().unwrap();
        let frame = layer.visible(0.0, 1120.0, 576.0);
        assert_eq!(
            frame.iter().map(|p| p.id.unwrap()).collect::<Vec<_>>(),
            vec!["field-a", "field-b"]
        );
        assert!(frame[0].rect[0] + frame[0].rect[2] > frame[1].rect[0]);
        assert_eq!(frame[0].rect, [260.0, 276.0, 800.0, 400.0]);
        assert!(layer.visible(1000.0, 1120.0, 576.0).is_empty());
        assert!(layer.visible(1000000.0, 1120.0, 576.0).is_empty());
    }

    #[test]
    fn resizing_and_sampling_cannot_reselect_or_move_the_world() {
        let layer = finite();
        let a = layer.visible(50.0, 1120.0, 576.0);
        let wide = layer.visible(50.0, 2560.0, 1152.0);
        assert_eq!(a, layer.visible(50.0, 1120.0, 576.0));
        assert_eq!(a[0].rect[2..], wide[0].rect[2..]);
        assert_eq!(a[0].rect[0] - 560.0, wide[0].rect[0] - 1280.0);
        assert_eq!(a[0].rect[1] - 576.0, wide[0].rect[1] - 1152.0);
        let next = layer.visible(51.0, 1120.0, 576.0);
        assert_eq!(a[0].rect[0] - next[0].rect[0], 4.0);
    }

    #[test]
    fn overlapping_tiles_keep_absolute_order_through_wrap_and_crop() {
        let mut layer = finite();
        layer.mode = Mode::Overlap {
            step: 600.0,
            alternating: true,
        };
        layer.validate().unwrap();
        for distance in [0.0, 149.9, 150.1, 300.0, 1000000.0] {
            let frame = layer.visible(distance, 4096.0, 600.0);
            assert!(frame.len() <= layer.maximum_quads());
            let mut horizontal: Vec<_> = frame.iter().collect();
            horizontal.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
            assert!(horizontal[0].rect[0] <= 0.0);
            assert!(horizontal.last().unwrap().rect[0] + 800.0 >= 4096.0);
            assert!(
                horizontal
                    .windows(2)
                    .all(|p| p[0].rect[0] + 800.0 > p[1].rect[0])
            );
            let parity: Vec<_> = frame
                .iter()
                .map(|p| {
                    (((f64::from(p.rect[0]) + distance * 4.0 - 2048.0) / 600.0).round() as i64)
                        .rem_euclid(2)
                })
                .collect();
            assert!(parity.windows(2).all(|p| p[0] <= p[1]));
        }
        layer.mode = Mode::Overlap {
            step: 399.0,
            alternating: true,
        };
        assert!(layer.validate().is_err());
    }

    #[test]
    fn seeded_join_dressing_stays_attached_and_varies_over_a_half_hour() {
        let mut layer = finite();
        layer.width = 300.0;
        layer.height = 160.0;
        let recipe = SeamCover {
            step: 600.0,
            seed: 987,
            variants: 3,
            variant: 0,
            density: 1.0,
        };
        let mut layouts = std::collections::BTreeSet::new();
        for second in 0..1800 {
            // A diagnostic 7px/s middle plane; this is an accelerated computation,
            // not a native half-hour playback or a claim of enough painted variety.
            let distance = second as f64 * 1.75;
            let mut all = Vec::new();
            for variant in 0..3 {
                layer.mode = Mode::SeamCover(SeamCover {
                    variant,
                    ..recipe.clone()
                });
                layer.validate().unwrap();
                let frame = layer.visible(distance, 1120.0, 576.0);
                assert_eq!(frame, layer.visible(distance, 1120.0, 576.0));
                assert!(frame.len() <= layer.maximum_quads());
                for piece in frame {
                    assert!(
                        (piece.rect[1] + piece.rect[3] - (576.0 + layer.top + layer.height)).abs()
                            < 1.0
                    );
                    let centre =
                        f64::from(piece.rect[0] + piece.rect[2] * 0.5) + distance * 4.0 - 560.0;
                    assert!((centre - (centre / 600.0).round() * 600.0).abs() < 1.0);
                    all.push((variant, piece.rect[2].to_bits()));
                }
            }
            layouts.insert(all);
        }
        assert!(
            layouts.len() > 30,
            "geometric dressing should not repeat a short layout cycle"
        );
        // Asset reuse still exists: three diagnostic variants are not a production
        // thirty-minute art library. Count distinct layouts without hiding that.
    }

    #[test]
    fn quiet_loops_keep_adjacent_boundaries_and_reject_bad_geometry() {
        let mut layer = finite();
        layer.mode = Mode::Loop;
        for distance in [0.0, 199.9, 200.1, 1000000.0] {
            let frame = layer.visible(distance, 4096.0, 600.0);
            assert!(frame[0].rect[0] <= 0.0);
            for pair in frame.windows(2) {
                assert_eq!(pair[0].rect[0] + pair[0].rect[2], pair[1].rect[0]);
            }
            assert_eq!(frame.len(), layer.maximum_quads());
        }
        let mut layer = finite();
        if let Mode::Finite(p) = &mut layer.mode {
            p[1].id = p[0].id.clone();
        }
        assert!(layer.validate().is_err());
        layer.width = f32::NAN;
        assert!(layer.validate().is_err());
    }
}
