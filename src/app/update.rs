use super::*;
impl Carriage {
    pub(super) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            message @ (Message::ToggleSunRays
            | Message::CycleShading
            | Message::ToggleDevPanel
            | Message::SetDayHour(_)
            | Message::SetDayRate(_)
            | Message::SetDebugTab(_)) => self.update_debug(message),
            message @ (Message::CycleAnchor
            | Message::CycleWeather
            | Message::RefreshWeather
            | Message::WeatherPulse
            | Message::WeatherFetched(..)) => self.update_world(message),
            Message::StationHover(hovered) => {
                self.station_hovered = hovered;
                Task::none()
            }
            Message::ToggleStationControls => {
                self.station_pinned = !self.station_pinned;
                Task::none()
            }
            Message::ToggleRouteMap => {
                self.map_open = !self.map_open;
                Task::none()
            }
            Message::ClockTick(now) => {
                self.journey.tick(now);
                if self.journey.stopped() {
                    self.speed = 0.0;
                    self.last_tick = None;
                }
                if !self.scenery_is_moving()
                    && self.daylight.rate > 0.0
                    && self.daylight.rate <= 60.0
                {
                    self.daylight.tick(now);
                }
                Task::none()
            }
            Message::Depart => {
                if matches!(
                    self.journey.phase,
                    crate::journey::Phase::Ready
                        | crate::journey::Phase::Decision
                        | crate::journey::Phase::AtStation
                ) {
                    self.scenic_stop = crate::motion::ScenicStop::default();
                    self.speed = 0.0;
                }
                self.journey.depart(Instant::now());
                self.last_tick = None;
                Task::none()
            }
            Message::StopHere => {
                self.journey.stop(Instant::now());
                self.last_tick = None;
                Task::none()
            }
            Message::PauseTimer => {
                self.journey.toggle_pause(Instant::now());
                Task::none()
            }
            Message::ResetTimer => {
                self.journey.reset();
                self.speed = 0.0;
                self.scenic_stop = crate::motion::ScenicStop::default();
                self.last_tick = None;
                Task::none()
            }
            Message::ReviseEstimate(minutes) => {
                self.journey.revise_estimate(minutes, Instant::now());
                self.duration_draft = self.journey.minutes.to_string();
                Task::none()
            }
            Message::DurationChanged(value) => {
                if value.len() <= 3 && value.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(minutes) = value.parse::<u32>()
                        && (1..=240).contains(&minutes)
                    {
                        self.journey.configure(minutes);
                    }
                    self.duration_draft = value;
                }
                Task::none()
            }
            Message::DraftChanged(value) => {
                self.draft = value;
                Task::none()
            }
            Message::AddTask => {
                let text = self.draft.trim();
                if !text.is_empty() {
                    self.tasks.push(Todo {
                        text: text.into(),
                        done: false,
                    });
                    self.draft.clear();
                }
                Task::none()
            }
            Message::ToggleTask(index, done) => {
                if let Some(task) = self.tasks.get_mut(index) {
                    task.done = done;
                }
                Task::none()
            }
            Message::CycleMotionStyle => {
                if self.dev {
                    self.motion_style = self.motion_style.next();
                }
                Task::none()
            }
            Message::CyclePace => {
                if self.dev {
                    self.pace = (self.pace + 1) % 3;
                }
                Task::none()
            }
            Message::ToggleMotion => {
                self.moving = !self.moving;
                self.last_tick = None;
                self.last_environment_tick = Instant::now();
                Task::none()
            }
            Message::ToggleScenicStop => {
                if self.journey.phase == crate::journey::Phase::Travelling && self.moving {
                    self.scenic_stop.toggle(self.speed);
                    self.last_tick = None;
                }
                Task::none()
            }
            Message::Tick(now) => {
                self.daylight.tick(now);
                self.environment.tick(
                    now.saturating_duration_since(self.last_environment_tick)
                        .as_secs_f32()
                        .min(0.1),
                    self.moving,
                );
                self.last_environment_tick = now;
                // Read the authoritative deadline before integrating scenery. The
                // separate ClockTick still owns countdown/progress transitions.
                if self.journey.phase == crate::journey::Phase::Travelling
                    && self.journey.scenery_pace(now) == 0.0
                {
                    self.speed = 0.0;
                    self.last_tick = None;
                    return Task::none();
                }
                if self.scenery_is_moving() {
                    if let Some(previous) = self.last_tick {
                        let delta = now
                            .saturating_duration_since(previous)
                            .as_secs_f64()
                            .min(0.1);
                        let target = crate::motion::target(
                            self.motion_style,
                            self.travel,
                            crate::motion::PACES[self.pace] * self.journey.scenery_pace(now),
                        );
                        self.speed = self.scenic_stop.advance(self.speed, target, delta);
                        let previous_travel = self.travel;
                        self.travel += delta * self.speed;
                        if self.travel > previous_travel {
                            self.london.advance(previous_travel, self.travel, delta);
                        }
                    }
                    self.last_tick = Some(now);
                }
                Task::none()
            }
            Message::Quit => iced::exit(),
            Message::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::F4),
                ..
            }) => {
                self.map_open = !self.map_open;
                Task::none()
            }
            Message::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            }) if self.map_open => {
                self.map_open = false;
                Task::none()
            }
            Message::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::F3),
                ..
            }) => {
                if self.dev {
                    self.dev_panel = !self.dev_panel;
                }
                Task::none()
            }
            Message::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::F2),
                ..
            }) => {
                self.station_pinned = !self.station_pinned;
                Task::none()
            }
            Message::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if modifiers.command() && key.as_ref() == keyboard::Key::Character("q") =>
            {
                iced::exit()
            }
            Message::Keyboard(_) => Task::none(),
            message @ (Message::Capture | Message::Captured(_) | Message::CaptureWritten(_)) => {
                self.update_capture(message)
            }
        }
    }
}
