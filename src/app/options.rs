use std::path::PathBuf;
#[derive(Clone)]
pub struct RunOptions {
    pub capture: Option<PathBuf>,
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
    pub weather_probe: bool,
    pub debug_tab: usize,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            capture: None,
            moving: true,
            motion_style: crate::motion::MotionStyle::Rolling,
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
            weather_probe: false,
            debug_tab: 0,
        }
    }
}

impl RunOptions {
    pub fn parse_env() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let mut options = RunOptions::default();
        let mut map_path = None;
        let mut universe = None;
        let mut route_id = None;
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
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
                        "A Quiet Carriage — Rust frontend prototype\n\n  --view outside         Explicitly select the default Outside view\n  --motion STYLE         calm / rolling / express (decorative only)\n  --paused               Start with decorative motion paused\n  --scene-time SECONDS   Initial decorative travel offset (diagnostic)\n  --start-journey        Depart immediately with a 25 minute journey\n  --dev / --no-dev       Enable / disable development tools (currently on)\n  --day-hour HOUR        Initial lighting preview hour, 0–24\n  --day-rate RATE        Initial world clock multiplier, 0–3600 (debug)\n  --lighting MODE        lit / normals / albedo / emission (diagnostic)\n  --board-controls       Pin timer controls open (diagnostic)\n  --route-map            Open the two-point route map (F4 toggles it)\n  --place PLACE          preview / london / rome\n  --debug-tab TAB        world / weather / render\n  --weather-probe        Fetch one selected capital snapshot and exit\n  --weather-preview KIND clear / overcast / rain (offline)\n  --capture PATH         Capture this window to PNG and exit\n"
                    );
                    println!(
                        "  --map PATH             Load an authored route graph\n  --universe NUMBER      Select its universe iteration\n  --route LINK_ID        Select an available leg in that universe"
                    );
                    return Ok(None);
                }
                _ => return Err(format!("Unknown argument: {}", arg.to_string_lossy()).into()),
            }
        }

        if !options.weather_probe {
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
