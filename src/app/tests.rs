use super::*;

fn send(app: &mut Carriage, message: Message) {
    let _ = app.update(message);
}

#[test]
fn cloud_wind_continues_at_a_train_stop_but_animation_pause_freezes_it() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    assert!(!app.scenery_is_moving());
    assert!(app.atmosphere_is_moving());
    let before = app.environment.cloud_travel;
    send(&mut app, Message::Tick(now + Duration::from_millis(100)));
    assert!(app.environment.cloud_travel > before);
    assert_eq!(app.travel, 0.0);
    send(&mut app, Message::ToggleMotion);
    assert!(!app.atmosphere_is_moving());
    let held = app.environment.cloud_travel;
    send(&mut app, Message::Tick(now + Duration::from_secs(10)));
    assert_eq!(app.environment.cloud_travel, held);
    send(&mut app, Message::ToggleMotion);
    send(&mut app, Message::Tick(now + Duration::from_secs(100)));
    assert!(app.environment.cloud_travel > held);
    assert!(app.environment.cloud_travel - held < 0.5);
    assert_eq!(app.travel, 0.0);
}

fn press(app: &mut Carriage, key: keyboard::key::Named) {
    send(
        app,
        Message::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modified_key: keyboard::Key::Named(key),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        }),
    );
}

#[test]
fn bound_art_is_reused_without_owning_the_focus_clock() {
    let artwork =
        ui::Artwork::load_selected(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), None).unwrap();
    let pixels = artwork.hills.pixels.clone();
    let (mut app, _) = Carriage::new(RunOptions {
        artwork: Some(artwork),
        moving: false,
        ..Default::default()
    });
    assert!(std::sync::Arc::ptr_eq(&pixels, &app.art.hills.pixels));
    let now = Instant::now();
    app.journey.depart(now);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(30)));
    assert_eq!(app.journey.remaining.as_secs(), 1470);
    assert_eq!(app.travel, 0.0);
}

#[test]
fn configured_endpoints_reach_the_app_without_changing_focus_time() {
    let mut map = crate::route::network::Network::builtin();
    map.places.get_mut("lille").unwrap().name = "A renamed destination".into();
    let (app, _) = Carriage::new(RunOptions {
        route: map.select(None, None).unwrap(),
        ..Default::default()
    });
    assert_eq!(app.route.to.name, "A renamed destination");
    assert_eq!(app.route.from.name, "London");
    assert_eq!(app.journey.remaining.as_secs(), 1500);
}

#[test]
fn map_keyboard_actions_and_timer_pause_preserve_the_focus_leg() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.depart(now);
    app.journey.tick(now + Duration::from_secs(750));
    let remaining = app.journey.remaining;
    press(&mut app, keyboard::key::Named::F4);
    assert!(app.map_open);
    press(&mut app, keyboard::key::Named::Escape);
    assert!(!app.map_open);
    assert_eq!(app.journey.remaining, remaining);
    assert_eq!(app.journey.progress(), 0.5);

    app.journey.toggle_pause(now + Duration::from_secs(750));
    send(
        &mut app,
        Message::ClockTick(now + Duration::from_secs(1000)),
    );
    assert_eq!(app.journey.progress(), 0.5);
    app.journey
        .revise_estimate(5, now + Duration::from_secs(1000));
    assert_eq!(app.journey.progress(), 0.5);
    app.journey.toggle_pause(now + Duration::from_secs(1000));
    send(
        &mut app,
        Message::ClockTick(now + Duration::from_secs(2050)),
    );
    assert_eq!(app.journey.progress(), 1.0);
    assert_eq!(app.journey.phase, crate::journey::Phase::Decision);
    app.journey.depart(now + Duration::from_secs(2050));
    assert_eq!(app.journey.progress(), 0.0);
}

#[test]
fn scenic_stop_brakes_without_jumping_and_focus_continues_at_standstill() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.depart(now);
    for i in 0..=100 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(i * 100)),
        );
    }
    let moving_speed = app.scene_frame().speed;
    let before_braking = app.travel;
    send(&mut app, Message::ToggleScenicStop);
    assert_eq!(app.travel, before_braking);
    assert_eq!(app.scene_frame().speed, moving_speed);
    for i in 100..=141 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(i * 100)),
        );
    }
    assert!(app.scenic_stop.held());
    assert!(!app.scenery_is_moving());
    assert_eq!(app.scene_frame().speed, 0.0);
    assert!(app.travel > before_braking);
    let parked = app.travel;
    send(&mut app, Message::Tick(now + Duration::from_secs(90)));
    send(&mut app, Message::ClockTick(now + Duration::from_secs(90)));
    assert_eq!(app.travel, parked);
    assert_eq!(app.journey.remaining.as_secs(), 1410);
    assert!(app.journey.progress() > 0.0);

    send(&mut app, Message::ToggleScenicStop);
    send(&mut app, Message::Tick(now + Duration::from_secs(100)));
    assert_eq!(app.travel, parked);
    send(&mut app, Message::Tick(now + Duration::from_millis(100100)));
    assert!(app.travel > parked);
    let target = crate::motion::target(app.motion_style, parked, crate::motion::PACES[app.pace]);
    assert!(app.scene_frame().speed > 0.0 && f64::from(app.scene_frame().speed) < target * 0.1);
    send(
        &mut app,
        Message::ClockTick(now + Duration::from_secs(1500)),
    );
    assert_eq!(app.journey.progress(), 1.0);
    assert_eq!(app.scene_frame().speed, 0.0);
}

#[test]
fn scenery_pause_and_task_completion_do_not_pause_the_journey() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.configure(1);
    app.journey.depart(now);
    send(&mut app, Message::ToggleMotion);
    send(&mut app, Message::DraftChanged("Tea".into()));
    send(&mut app, Message::AddTask);
    send(&mut app, Message::ToggleTask(0, true));
    send(&mut app, Message::ClockTick(now + Duration::from_secs(60)));
    assert_eq!(app.journey.phase, crate::journey::Phase::Decision);
}

#[test]
fn pace_changes_travel_rate_without_changing_offset_or_timer() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.depart(now);
    send(&mut app, Message::Tick(now));
    send(&mut app, Message::CyclePace);
    assert_eq!(app.travel, 0.0);
    for i in 1..=100 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(i * 100)),
        );
    }
    assert!(app.travel > 44.0 && app.travel < 49.0);
    assert_eq!(app.journey.remaining.as_secs(), 1500);
}

#[test]
fn long_leg_slows_scenery_without_changing_the_clock_rate() {
    let (mut standard, _) = Carriage::new(RunOptions::default());
    let (mut long, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    long.journey.configure(50);
    standard.journey.depart(now);
    long.journey.depart(now);
    long.journey.configure(25);
    for step in 0..=100 {
        let tick = now + Duration::from_millis(step * 100);
        send(&mut standard, Message::Tick(tick));
        send(&mut long, Message::Tick(tick));
    }
    assert!(long.travel < standard.travel * 0.75);
    send(&mut long, Message::ClockTick(now + Duration::from_secs(10)));
    assert_eq!(long.journey.remaining, Duration::from_secs(2990));

    let arrival = now + Duration::from_secs(3000);
    send(&mut long, Message::ClockTick(arrival));
    let parked = long.travel;
    send(
        &mut long,
        Message::Tick(arrival + Duration::from_millis(100)),
    );
    assert_eq!(long.scene_frame().distance, parked);
    assert_eq!(long.scene_frame().speed, 0.0);
    send(&mut long, Message::Depart);
    let departure = Instant::now();
    send(&mut long, Message::Tick(departure));
    assert_eq!(long.scene_frame().distance, parked);
    send(
        &mut long,
        Message::Tick(departure + Duration::from_millis(100)),
    );
    assert!(long.scene_frame().distance > parked);
    let target = crate::motion::target(long.motion_style, parked, crate::motion::PACES[long.pace]);
    assert!(f64::from(long.scene_frame().speed) < target * 0.1);
}

#[test]
fn daylight_acceleration_ignores_scenery_pause_and_focus_time() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.daylight = Daylight::new(12.0, now);
    app.daylight.set_rate(3600.0, now);
    app.journey.depart(now);
    app.moving = false;
    send(&mut app, Message::Tick(now + Duration::from_secs(6)));
    assert_eq!(app.daylight.hour, 18.0);
    assert_eq!(app.travel, 0.0);
    assert_eq!(app.journey.remaining.as_secs(), 1500);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(6)));
    assert_eq!(app.journey.remaining.as_secs(), 1494);
}
#[test]
fn disabled_debug_mode_rejects_debug_controls() {
    let (mut app, _) = Carriage::new(RunOptions {
        dev: false,
        ..Default::default()
    });
    send(&mut app, Message::ToggleDevPanel);
    send(&mut app, Message::CyclePace);
    send(&mut app, Message::CycleShading);
    send(&mut app, Message::CycleAnchor);
    send(&mut app, Message::CycleWeather);
    assert_eq!(app.environment.anchor, Anchor::Preview);
    assert_eq!(app.environment.preset, 0);
    assert_eq!(app.shading_mode, 0);
    send(&mut app, Message::SetDayHour(22.0));
    send(&mut app, Message::SetDayRate(3600.0));
    assert!(!app.dev_panel);
    assert_eq!(app.pace, 1);
    assert_eq!(app.daylight.hour, 12.0);
    assert_eq!(app.daylight.rate, 0.0);
    send(&mut app, Message::StationHover(true));
    assert!(app.station_hovered);
    assert!(!app.station_pinned);
    send(&mut app, Message::ToggleStationControls);
    send(&mut app, Message::StationHover(false));
    assert!(app.station_pinned);
}

#[test]
fn platform_stop_freezes_distance_and_departure_has_no_motion_jump() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.configure(1);
    app.journey.depart(now);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(60)));
    send(&mut app, Message::StopHere);
    assert!(app.journey.stopped());
    let parked = app.travel;
    send(&mut app, Message::Tick(now + Duration::from_secs(100)));
    assert_eq!(app.travel, parked);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(400)));
    assert!(app.journey.stopped());
    send(&mut app, Message::Depart);
    let departure = Instant::now();
    send(&mut app, Message::Tick(departure));
    assert_eq!(app.travel, parked);
    send(
        &mut app,
        Message::Tick(departure + Duration::from_millis(50)),
    );
    assert!(app.travel > parked);
}

#[test]
fn task_entry_rejects_blanks_and_keeps_literal_unicode() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    send(&mut app, Message::DraftChanged("   ".into()));
    send(&mut app, Message::AddTask);
    assert!(app.tasks.is_empty());
    send(
        &mut app,
        Message::DraftChanged("  Read İstanbul — <chapter 1>  ".into()),
    );
    send(&mut app, Message::AddTask);
    assert_eq!(app.tasks[0].text, "Read İstanbul — <chapter 1>");
    assert!(!app.tasks[0].done);
    assert!(app.draft.is_empty());
    send(&mut app, Message::ToggleTask(0, true));
    assert!(app.tasks[0].done);
    send(&mut app, Message::ToggleTask(0, false));
    assert!(!app.tasks[0].done);
}

#[test]
fn scenery_controls_leave_the_task_list_alone() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    send(&mut app, Message::DraftChanged("Make tea".into()));
    send(&mut app, Message::AddTask);
    send(&mut app, Message::ToggleTask(0, true));
    send(&mut app, Message::ToggleMotion);
    assert!(!app.moving);
    assert_eq!(app.tasks[0].text, "Make tea");
    assert!(app.tasks[0].done);
}

#[test]
fn pause_and_resume_do_not_jump_forward_through_elapsed_time() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    send(&mut app, Message::Tick(now));
    send(&mut app, Message::Tick(now + Duration::from_millis(50)));
    assert_eq!(app.travel, 0.0);
    assert_eq!(app.scene_frame().speed, 0.0);
    send(&mut app, Message::Depart);
    send(&mut app, Message::Tick(now + Duration::from_millis(100)));
    send(&mut app, Message::Tick(now + Duration::from_millis(150)));
    let before_pause = app.travel;
    assert!(before_pause > 0.0);
    assert!(app.scene_frame().speed < 0.2);
    send(&mut app, Message::ToggleMotion);
    send(&mut app, Message::Tick(now + Duration::from_secs(100)));
    assert_eq!(app.travel, before_pause);
    send(&mut app, Message::ToggleMotion);
    send(&mut app, Message::Tick(now + Duration::from_secs(200)));
    assert_eq!(app.travel, before_pause);
    send(&mut app, Message::Tick(now + Duration::from_secs(201)));
    assert!(app.travel > before_pause);
    assert!(app.travel - before_pause < 0.2);
}

#[test]
fn paused_real_time_sky_advances_on_the_low_frequency_clock() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.moving = false;
    app.daylight = Daylight::new(12., now);
    app.daylight.set_rate(1., now);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(60)));
    assert!((app.daylight.hour - (12. + 1. / 60.)).abs() < 0.0001);
    assert_eq!(app.travel, 0.0);
}

#[test]
fn expressive_motion_and_render_snapshots_cannot_revise_eta() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.depart(now);
    let deadline = app.journey.remaining;
    assert_eq!(app.motion_style, crate::motion::MotionStyle::Express);
    assert_eq!(crate::motion::PACES[app.pace], 2.4);
    send(&mut app, Message::CycleMotionStyle);
    assert_eq!(app.motion_style, crate::motion::MotionStyle::Calm);
    send(&mut app, Message::CycleMotionStyle);
    send(&mut app, Message::CycleMotionStyle);
    assert_eq!(app.motion_style, crate::motion::MotionStyle::Express);
    send(&mut app, Message::Tick(now));
    send(&mut app, Message::Tick(now + Duration::from_millis(100)));
    let frame = app.scene_frame();
    assert_eq!(frame.distance, app.travel);
    assert!(frame.speed > 0.0);
    assert_eq!(app.journey.remaining, deadline);
    send(&mut app, Message::ToggleMotion);
    assert_eq!(app.scene_frame().speed, 0.0);
    assert_eq!(frame.distance, app.travel); // copied snapshot stays unchanged
}

#[test]
fn london_exit_holds_for_thirty_moving_seconds_then_reveals_country_spatially() {
    let (mut app, _) = Carriage::new(RunOptions {
        scene_time: 28.0,
        ..Default::default()
    });
    let now = Instant::now();
    app.journey.depart(now);
    send(&mut app, Message::Tick(now));
    for step in 1..=250 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    let before_pause = app.travel;
    send(&mut app, Message::ToggleMotion);
    send(&mut app, Message::Tick(now + Duration::from_secs(60)));
    assert_eq!(app.travel, before_pause);
    assert!(!app.scene_frame().london.city_exit_started());
    assert_eq!(app.scene_frame().london.exit_distance(), None);

    send(&mut app, Message::ToggleMotion);
    for step in 600..=640 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert!(!app.scene_frame().london.city_exit_started());
    let exit = app.scene_frame().london.exit_distance();
    for step in 641..=652 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert!(app.scene_frame().london.city_exit_started());
    let exit = app.scene_frame().london.exit_distance().or(exit).unwrap();
    assert!(exit <= app.travel);
    for step in 653..=671 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert_eq!(app.scene_frame().london.exit_distance(), Some(exit));
    send(&mut app, Message::ClockTick(now + Duration::from_secs(67)));
    assert_eq!(app.journey.remaining, Duration::from_secs(1433));
}

#[test]
fn arrival_deadline_stops_scenery_before_a_delayed_clock_notification() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.journey.configure(1);
    app.journey.depart(now);
    for step in 0..=599 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    let last_distance = app.travel;
    assert!(app.scene_frame().speed > 0.0);
    send(&mut app, Message::Tick(now + Duration::from_secs(60)));
    assert_eq!(app.travel, last_distance);
    assert_eq!(app.scene_frame().speed, 0.0);
    // Frames consult the deadline but do not own countdown/progress mutation.
    assert_eq!(app.journey.remaining, Duration::from_secs(60));
    send(&mut app, Message::ClockTick(now + Duration::from_secs(90)));
    assert_eq!(app.journey.phase, crate::journey::Phase::Decision);
    assert_eq!(app.journey.progress(), 1.0);
    assert_eq!(app.travel, last_distance);
}

#[test]
fn arrival_through_eta_edit_cannot_lend_old_speed_to_the_next_leg() {
    let (mut app, _) = Carriage::new(RunOptions {
        scene_time: 100.0,
        ..Default::default()
    });
    // Exercise real action timestamps with an already elapsed deadline, without
    // changing the machine clock or waiting for a minute during the test.
    let departure = Instant::now() - Duration::from_secs(61);
    app.journey.configure(1);
    app.journey.depart(departure);
    for step in 0..=100 {
        send(
            &mut app,
            Message::Tick(departure + Duration::from_millis(step * 100)),
        );
    }
    assert!(app.scene_frame().speed > 1.0);
    let parked = app.travel;
    send(&mut app, Message::ReviseEstimate(5));
    assert_eq!(app.journey.phase, crate::journey::Phase::Decision);
    send(&mut app, Message::Depart);
    assert_eq!(app.scene_frame().speed, 0.0);
    assert_eq!(app.travel, parked);
    assert!(app.scene_frame().london.city_exit_started());
    let resumed = Instant::now();
    send(&mut app, Message::Tick(resumed));
    assert_eq!(app.travel, parked);
    send(
        &mut app,
        Message::Tick(resumed + Duration::from_millis(100)),
    );
    assert!(app.travel > parked && app.travel - parked < crate::motion::PACES[app.pace] * 0.02);
    assert!(app.scene_frame().london.city_exit_started());
}

#[test]
fn direct_trip_revisions_hold_arrival_and_reset_preserve_independent_state() {
    let (mut app, _) = Carriage::new(RunOptions::default());
    let now = Instant::now();
    app.daylight = Daylight::new(12.0, now);
    app.daylight.set_rate(60.0, now);
    send(&mut app, Message::DraftChanged("Keep this note".into()));
    send(&mut app, Message::AddTask);
    send(&mut app, Message::ToggleTask(0, true));
    app.journey.configure(1);
    app.journey.depart(now);
    for step in 0..=300 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    send(&mut app, Message::ClockTick(now + Duration::from_secs(30)));
    let position = app.journey.progress();
    app.journey
        .revise_estimate(5, now + Duration::from_secs(30));
    assert_eq!(app.journey.progress(), position);
    app.journey
        .revise_estimate(-5, now + Duration::from_secs(30));
    assert_eq!(app.journey.progress(), position);
    assert_eq!(app.journey.remaining, Duration::from_secs(60));
    for step in 301..=850 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    send(&mut app, Message::ClockTick(now + Duration::from_secs(85)));
    assert!(app.scene_frame().london.city_exit_started());
    assert_eq!(app.journey.remaining, Duration::from_secs(5));
    app.journey.toggle_pause(now + Duration::from_secs(85));
    let progress_at_pause = app.journey.progress();
    send(&mut app, Message::ToggleScenicStop);
    for step in 851..=892 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert!(app.scenic_stop.held());
    let parked = app.travel;
    send(&mut app, Message::ClockTick(now + Duration::from_secs(100)));
    assert_eq!(app.journey.progress(), progress_at_pause);
    assert_eq!(app.journey.remaining, Duration::from_secs(5));
    app.journey.toggle_pause(now + Duration::from_secs(100));
    send(&mut app, Message::ClockTick(now + Duration::from_secs(105)));
    assert_eq!(app.journey.phase, crate::journey::Phase::Decision);
    assert_eq!(app.journey.progress(), 1.0);
    assert_eq!(app.travel, parked);
    assert_eq!(app.scene_frame().speed, 0.0);
    assert!((app.daylight.hour - 13.75).abs() < 0.0001);
    send(&mut app, Message::ResetTimer);
    assert_eq!(app.journey.phase, crate::journey::Phase::Ready);
    assert_eq!(app.journey.progress(), 0.0);
    assert_eq!(app.journey.remaining, Duration::from_secs(60));
    assert!(!app.scenic_stop.requested());
    assert_eq!(app.travel, parked);
    assert!(app.scene_frame().london.city_exit_started());
    assert_eq!(app.tasks[0].text, "Keep this note");
    assert!(app.tasks[0].done);
    send(&mut app, Message::Tick(now + Duration::from_secs(106)));
    assert_eq!(app.travel, parked);
    assert_eq!(app.route.to.name, "Lille");
}
