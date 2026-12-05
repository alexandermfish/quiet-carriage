use std::path::PathBuf;
#[derive(Clone)]
pub struct RunOptions {
    pub artwork: Option<crate::ui::Artwork>,
    pub capture: Option<PathBuf>,
    pub capture_frames: u16,
    pub capture_interval_ms: u64,
    pub capture_stop_distance: Option<f64>,
    pub window_size: [u32; 2],
    pub moving: bool,
    pub motion_style: crate::motion::MotionStyle,
    pub scene_time: f64,
    pub start_journey: bool,
    pub dev: bool,
    pub day_hour: f64,
    pub day_rate: f64,
    pub board_controls: bool,
    pub route_map: bool,
    pub route: crate::route::network::Leg,
    pub shading_mode: u32,
    pub anchor: super::Anchor,
    pub weather_preset: usize,
    pub cloud_cover: Option<f32>,
    pub weather_probe: bool,
    pub debug_tab: usize,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            artwork: None,
            capture: None,
            capture_frames: 1,
            capture_interval_ms: 250,
            capture_stop_distance: None,
            window_size: [1120, 720],
            moving: true,
            motion_style: crate::motion::MotionStyle::Express,
            scene_time: 0.0,
            start_journey: false,
            dev: true,
            day_hour: 12.0,
            day_rate: 0.0,
            board_controls: false,
            route_map: false,
            route: crate::route::network::Network::builtin()
                .select(None, None)
                .expect("built-in default leg"),
            shading_mode: 0,
            anchor: super::Anchor::Preview,
            weather_preset: 0,
            cloud_cover: None,
            weather_probe: false,
            debug_tab: 0,
        }
    }
}

impl RunOptions {
    pub fn parse_env() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let mut options = RunOptions::default();
        let mut map_path = None;
        let mut asset_path = None;
        let mut study_path = None;
        let mut universe = None;
        let mut route_id = None;
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--capture-stop-distance") => {
                    let distance: f64 = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("--capture-stop-distance needs 1–10000")?
                        .parse()?;
                    if !(1.0..=10000.0).contains(&distance) {
                        return Err("--capture-stop-distance needs 1–10000".into());
                    }
                    options.capture_stop_distance = Some(distance);
                }
                Some("--capture-frames") => {
                    options.capture_frames = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("--capture-frames needs 1–240")?
                        .parse()?;
                    if !(1..=240).contains(&options.capture_frames) {
                        return Err("--capture-frames needs 1–240".into());
                    }
                }
                Some("--capture-interval-ms") => {
                    options.capture_interval_ms = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("--capture-interval-ms needs 100–5000")?
                        .parse()?;
                    if !(100..=5000).contains(&options.capture_interval_ms) {
                        return Err("--capture-interval-ms needs 100–5000".into());
                    }
                }
                Some("--departure-study") => {
                    study_path = Some(PathBuf::from(
                        args.next().ok_or("--departure-study needs a manifest")?,
                    ));
                }
                Some("--window-size") => {
                    options.window_size = parse_window_size(
                        &args
                            .next()
                            .and_then(|v| v.into_string().ok())
                            .ok_or("--window-size needs WIDTHxHEIGHT")?,
                    )?;
                }
                Some("--capture") => {
                    options.capture = Some(PathBuf::from(
                        args.next().ok_or("--capture needs a PNG path")?,
                    ))
                }
                Some("--view") => match args.next().and_then(|v| v.into_string().ok()).as_deref() {
                    Some("outside") => {}
                    Some("window") => {
                        return Err("Window view is temporarily disabled".into());
                    }
                    _ => return Err("--view must be outside".into()),
                },
                Some("--debug-tab") => {
                    options.debug_tab =
                        match args.next().and_then(|v| v.into_string().ok()).as_deref() {
                            Some("world") => 0,
                            Some("weather") => 1,
                            Some("render") => 2,
                            _ => return Err("--debug-tab must be world, weather or render".into()),
                        };
                }
                Some("--weather-probe") => options.weather_probe = true,
                Some("--place") => {
                    options.anchor = match args.next().and_then(|v| v.into_string().ok()).as_deref()
                    {
                        Some("preview") => super::Anchor::Preview,
                        Some("london") => super::Anchor::London,
                        Some("rome") => super::Anchor::Rome,
                        _ => return Err("--place must be preview, london or rome".into()),
                    };
                }
                Some("--cloud-cover") => {
                    options.cloud_cover = Some(parse_cloud_cover(
                        &args
                            .next()
                            .and_then(|v| v.into_string().ok())
                            .ok_or("--cloud-cover needs 0–100")?,
                    )?);
                }
                Some("--weather-preview") => {
                    options.weather_preset = match args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .as_deref()
                    {
                        Some("clear") => 1,
                        Some("overcast") => 2,
                        Some("rain") => 3,
                        _ => return Err("--weather-preview must be clear, overcast or rain".into()),
                    };
                }
                Some("--dev") => options.dev = true,
                Some("--no-dev") => options.dev = false,
                Some("--board-controls") => options.board_controls = true,
                Some("--route-map") => options.route_map = true,
                Some("--map") => {
                    map_path = Some(PathBuf::from(args.next().ok_or("--map needs a JSON path")?))
                }
                Some("--assets-manifest") => {
                    asset_path = Some(PathBuf::from(
                        args.next().ok_or("--assets-manifest needs a TOML path")?,
                    ));
                }
                Some("--universe") => {
                    universe = Some(
                        args.next()
                            .and_then(|v| v.into_string().ok())
                            .ok_or("--universe needs an iteration number")?
                            .parse::<u32>()?,
                    );
                }
                Some("--route") => {
                    route_id = Some(
                        args.next()
                            .and_then(|v| v.into_string().ok())
                            .ok_or("--route needs a link ID")?,
                    )
                }
                Some("--lighting") => {
                    options.shading_mode =
                        match args.next().and_then(|v| v.into_string().ok()).as_deref() {
                            Some("lit") => 0,
                            Some("normals") => 1,
                            Some("albedo") => 2,
                            Some("emission") => 3,
                            _ => {
                                return Err(
                                    "--lighting must be lit, normals, albedo or emission".into()
                                );
                            }
                        };
                }
                Some("--day-rate") => {
                    options.day_rate = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("--day-rate needs 0–3600")?
                        .parse()?;
                    if !options.day_rate.is_finite() || !(0.0..=3600.0).contains(&options.day_rate)
                    {
                        return Err("--day-rate must be 0–3600".into());
                    }
                }
                Some("--day-hour") => {
                    options.day_hour = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("--day-hour needs 0–24")?
                        .parse()?;
                    if !options.day_hour.is_finite() || !(0.0..=24.0).contains(&options.day_hour) {
                        return Err("--day-hour must be 0–24".into());
                    }
                }
                Some("--start-journey") => options.start_journey = true,
                Some("--motion") => {
                    options.motion_style =
                        match args.next().and_then(|v| v.into_string().ok()).as_deref() {
                            Some("calm") => crate::motion::MotionStyle::Calm,
                            Some("rolling") => crate::motion::MotionStyle::Rolling,
                            Some("express") => crate::motion::MotionStyle::Express,
                            _ => return Err("--motion must be calm, rolling or express".into()),
                        };
                }
                Some("--paused") => options.moving = false,
                Some("--scene-time") => {
                    options.scene_time = args
                        .next()
                        .and_then(|value| value.into_string().ok())
                        .ok_or("--scene-time needs a nonnegative number of seconds")?
                        .parse()?;
                    if !options.scene_time.is_finite() || options.scene_time < 0.0 {
                        return Err("--scene-time must be finite and nonnegative".into());
                    }
                }
                Some("--help" | "-h") => {
                    println!(
                        "A Quiet Carriage — Rust frontend prototype\n\n  --view outside         Explicitly select the default Outside view\n  --motion STYLE         calm / rolling / express (decorative only)\n  --paused               Start with decorative motion paused\n  --scene-time SECONDS   Initial decorative travel offset (diagnostic)\n  --start-journey        Depart immediately with a 25 minute journey\n  --dev / --no-dev       Enable / disable development tools (currently on)\n  --day-hour HOUR        Initial lighting preview hour, 0–24\n  --day-rate RATE        Initial world clock multiplier, 0–3600 (debug)\n  --lighting MODE        lit / normals / albedo / emission (diagnostic)\n  --board-controls       Pin timer controls open (diagnostic)\n  --route-map            Open the two-point route map (F4 toggles it)\n  --place PLACE          preview / london / rome\n  --debug-tab TAB        world / weather / render\n  --weather-probe        Fetch one selected capital snapshot and exit\n  --cloud-cover PERCENT  Exact offline cloud coverage, 0–100\n  --weather-preview KIND clear / overcast / rain (offline)\n  --capture PATH         Capture this window to PNG and exit\n"
                    );
                    println!(
                        "  --map PATH             Load an authored route graph\n  --universe NUMBER      Select its universe iteration\n  --route LINK_ID        Select an available leg in that universe"
                    );
                    println!(
                        "  --assets-manifest PATH Load downland far/middle bindings (repository-relative)"
                    );
                    println!(
                        "  --window-size WxH      Request 760–4096 x 600–2160 logical pixels (diagnostic)"
                    );
                    println!(
                        "  --departure-study PATH Opt-in editable composition blockout, not production art"
                    );
                    println!(
                        "  --capture-frames N     Capture 1–240 actual native frames, then exit\n  --capture-interval-ms N Delay 100–5000ms after each write (default 250)"
                    );
                    return Ok(None);
                }
                _ => return Err(format!("Unknown argument: {}", arg.to_string_lossy()).into()),
            }
        }

        if (options.capture_frames > 1 || options.capture_stop_distance.is_some())
            && options.capture.is_none()
        {
            return Err("--capture-frames requires --capture".into());
        }
        if !options.weather_probe {
            options.artwork = Some(crate::ui::Artwork::load_selected(
                &std::env::current_dir()?,
                asset_path.as_deref(),
            )?);
            if let Some(path) = study_path {
                options
                    .artwork
                    .as_mut()
                    .expect("loaded artwork")
                    .load_study(&std::env::current_dir()?, &path)?;
            }
            let default_map = std::path::Path::new("assets/routes/map.json");
            let map = if let Some(path) = map_path {
                crate::route::network::Network::load(&path)?
            } else if default_map.exists() {
                crate::route::network::Network::load(default_map)?
            } else {
                crate::route::network::Network::builtin()
            };
            options.route = map.select(universe, route_id.as_deref())?;
        }
        Ok(Some(options))
    }
}

fn parse_cloud_cover(value: &str) -> Result<f32, &'static str> {
    let error = "--cloud-cover needs a finite percentage from 0 to 100";
    let cover: f32 = value.parse().map_err(|_| error)?;
    if !(0.0..=100.0).contains(&cover) {
        return Err(error);
    }
    Ok(cover / 100.0)
}

fn parse_window_size(value: &str) -> Result<[u32; 2], &'static str> {
    let error = "--window-size must be WIDTHxHEIGHT, width 760–4096, height 600–2160";
    let (width, height) = value.split_once('x').ok_or(error)?;
    if !width.bytes().all(|b| b.is_ascii_digit()) || !height.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error);
    }
    let size = [
        width.parse::<u32>().map_err(|_| error)?,
        height.parse::<u32>().map_err(|_| error)?,
    ];
    if !(760..=4096).contains(&size[0]) || !(600..=2160).contains(&size[1]) {
        return Err(error);
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::parse_window_size;

    #[test]
    fn exact_cloud_preview_rejects_nonfinite_and_out_of_range_values() {
        for (input, expected) in [("0", 0.0), ("50", 0.5), ("100", 1.0)] {
            assert_eq!(super::parse_cloud_cover(input), Ok(expected));
        }
        for input in ["NaN", "inf", "-1", "100.01", ""] {
            assert!(super::parse_cloud_cover(input).is_err());
        }
    }
    #[test]
    fn diagnostic_size_is_bounded_and_unambiguous() {
        assert_eq!(parse_window_size("760x600"), Ok([760, 600]));
        assert_eq!(parse_window_size("4096x2160"), Ok([4096, 2160]));
        for invalid in [
            "759x600",
            "760x599",
            "4097x720",
            "1120x2161",
            "NaNx720",
            "1120x720x2",
            "-760x600",
            "760.0x600",
            "760x",
            "760X600",
            "+760x600",
        ] {
            assert!(parse_window_size(invalid).is_err(), "{invalid}");
        }
    }
}
