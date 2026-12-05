use super::*;
pub fn run(options: RunOptions) -> iced::Result {
    let [width, height] = options.window_size;
    iced::application(
        move || Carriage::new(options.clone()),
        Carriage::update,
        Carriage::view,
    )
    .title("A Quiet Carriage")
    .theme(|_: &Carriage| ui::theme())
    .default_font(Font::with_name("Noto Sans"))
    .font(include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").as_slice())
    .font(include_bytes!("../../assets/fonts/NotoSerif-Regular.ttf").as_slice())
    .window(window::Settings {
        size: iced::Size::new(width as f32, height as f32),
        min_size: Some(iced::Size::new(760.0, 600.0)),
        position: window::Position::Centered,
        ..window::Settings::default()
    })
    .subscription(|app: &Carriage| {
        let keyboard = keyboard::listen().map(Message::Keyboard);
        let mut subscriptions = vec![keyboard];
        let animated = app.scenery_is_moving()
            || app.atmosphere_is_moving()
            || app.daylight.rate > 60.0
            || !app.environment.settled();
        if animated {
            subscriptions.push(iced::time::every(Duration::from_millis(33)).map(Message::Tick));
        }
        if app.journey.running() || (!animated && app.daylight.rate > 0.0) {
            subscriptions.push(iced::time::every(Duration::from_secs(1)).map(Message::ClockTick));
        }
        if app.environment.live {
            subscriptions
                .push(iced::time::every(Duration::from_secs(900)).map(|_| Message::WeatherPulse));
        }
        iced::Subscription::batch(subscriptions)
    })
    .run()
}

impl Carriage {
    pub(super) fn new(options: RunOptions) -> (Self, Task<Message>) {
        let capture = options.capture;
        let initial = if capture.is_some() {
            Task::perform(
                async {
                    tokio::time::sleep(Duration::from_millis(1800)).await;
                },
                |()| Message::Capture,
            )
        } else {
            Task::none()
        };
        let mut journey = Journey::default();
        if options.start_journey {
            journey.depart(Instant::now());
        }
        let mut daylight = Daylight::new(options.day_hour, Instant::now());
        if options.dev {
            daylight.set_rate(options.day_rate, Instant::now());
        }
        let mut environment = crate::environment::Environment::new(options.anchor);
        for _ in 0..options.weather_preset {
            environment.cycle_preset();
        }
        if let Some(cover) = options.cloud_cover {
            environment.live = false;
            environment.target.cloud = cover;
        }
        environment.weather = environment.target;
        let weather = if options.anchor != Anchor::Preview
            && options.weather_preset == 0
            && options.cloud_cover.is_none()
        {
            let (anchor, revision) = environment.begin_refresh().expect("capital refresh");
            Task::perform(crate::environment::provider::fetch(anchor), move |result| {
                Message::WeatherFetched(anchor, revision, result)
            })
        } else {
            Task::none()
        };
        (
            Self {
                environment,
                debug_tab: options.debug_tab,
                last_environment_tick: Instant::now(),
                sun_rays: true,
                shading_mode: options.shading_mode,
                dev: options.dev,
                dev_panel: options.dev,
                daylight,
                station_hovered: false,
                station_pinned: options.board_controls,
                map_open: options.route_map,
                journey,
                route: options.route,
                duration_draft: "25".into(),
                tasks: Vec::new(),
                draft: String::new(),
                moving: options.moving,
                art: options.artwork.unwrap_or_else(ui::Artwork::load),
                travel: options.scene_time,
                london: crate::scene::LondonDeparture::at_preview_distance(options.scene_time),
                pace: 1,
                speed: 0.0,
                scenic_stop: crate::motion::ScenicStop::default(),
                motion_style: options.motion_style,
                last_tick: None,
                capture,
                capture_frames: options.capture_frames,
                capture_index: 0,
                capture_interval_ms: options.capture_interval_ms,
                capture_stop_distance: options.capture_stop_distance,
                capture_started: Instant::now(),
                capture_requested_size: options.window_size,
            },
            Task::batch([initial, weather]),
        )
    }
}
