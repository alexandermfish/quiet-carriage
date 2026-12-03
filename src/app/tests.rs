use super::*;

fn send(app: &mut Carriage, message: Message) {
    let _ = app.update(message);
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
    assert!(app.travel > 26.0 && app.travel < 30.0);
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
    send(&mut long, Message::Tick(arrival + Duration::from_millis(100)));
    assert_eq!(long.scene_frame().distance, parked);
    assert_eq!(long.scene_frame().speed, 0.0);
    send(&mut long, Message::Depart);
    let departure = Instant::now();
    send(&mut long, Message::Tick(departure));
    assert_eq!(long.scene_frame().distance, parked);
    send(&mut long, Message::Tick(departure + Duration::from_millis(100)));
    assert!(long.scene_frame().distance > parked);
    assert!(long.scene_frame().speed < 0.2);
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
    send(&mut app, Message::Tick(departure + Duration::from_millis(50)));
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
fn london_exit_holds_for_thirty_moving_seconds_and_switches_at_black() {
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
    assert!(!app.scene_frame().london.countryside());
    assert_eq!(app.scene_frame().london.fade(), 0.0);

    send(&mut app, Message::ToggleMotion);
    for step in 600..=650 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert!(!app.scene_frame().london.countryside());
    assert!(app.scene_frame().london.fade() < 0.0001);
    for step in 651..=661 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert!(app.scene_frame().london.countryside());
    assert!(app.scene_frame().london.fade() > 0.95);
    for step in 662..=671 {
        send(
            &mut app,
            Message::Tick(now + Duration::from_millis(step * 100)),
        );
    }
    assert_eq!(app.scene_frame().london.fade(), 0.0);
    send(&mut app, Message::ClockTick(now + Duration::from_secs(67)));
    assert_eq!(app.journey.remaining, Duration::from_secs(1433));
}
