//! Coordinates independent journey, world, rendering and temporary task state.
mod capture;
mod debug;
mod options;
mod startup;
#[cfg(test)]
mod tests;
mod update;
mod world;
pub use crate::environment::Anchor;
use crate::{daylight::Daylight, journey::Journey, ui};
use iced::{Element, Font, Task, keyboard, window};
pub use options::RunOptions;
pub use startup::run;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
pub use world::weather_probe;
pub struct Carriage {
    pub(crate) debug_tab: usize,
    pub(crate) environment: crate::environment::Environment,
    last_environment_tick: Instant,
    pub(crate) sun_rays: bool,
    pub(crate) shading_mode: u32,
    pub(crate) dev: bool,
    pub(crate) dev_panel: bool,
    pub(crate) daylight: Daylight,
    pub(crate) station_hovered: bool,
    pub(crate) station_pinned: bool,
    pub(crate) map_open: bool,
    pub(crate) journey: Journey,
    pub(crate) route: crate::route::network::Leg,
    pub(crate) duration_draft: String,
    pub(crate) tasks: Vec<Todo>,
    pub(crate) draft: String,
    pub(crate) moving: bool,
    pub(crate) art: ui::Artwork,
    pub(crate) travel: f64,
    london: crate::scene::LondonDeparture,
    pub(crate) pace: usize,
    speed: f64,
    pub(crate) scenic_stop: crate::motion::ScenicStop,
    pub(crate) motion_style: crate::motion::MotionStyle,
    last_tick: Option<Instant>,
    capture: Option<PathBuf>,
    capture_frames: u16,
    capture_index: u16,
    capture_interval_ms: u64,
    capture_stop_distance: Option<f64>,
    capture_started: Instant,
    capture_requested_size: [u32; 2],
}

use crate::notes::Todo;

#[derive(Debug, Clone)]
pub enum Message {
    SetDebugTab(usize),
    CycleAnchor,
    CycleWeather,
    RefreshWeather,
    WeatherPulse,
    WeatherFetched(Anchor, u64, Result<crate::environment::Snapshot, String>),
    ToggleSunRays,
    CycleShading,
    ToggleDevPanel,
    SetDayHour(f64),
    SetDayRate(f64),
    StationHover(bool),
    ToggleStationControls,
    ToggleRouteMap,
    ClockTick(Instant),
    Depart,
    StopHere,
    PauseTimer,
    ResetTimer,
    DurationChanged(String),
    ReviseEstimate(i32),
    DraftChanged(String),
    AddTask,
    ToggleTask(usize, bool),
    ToggleMotion,
    ToggleScenicStop,
    CyclePace,
    CycleMotionStyle,
    Tick(Instant),
    Quit,
    Keyboard(keyboard::Event),
    Capture,
    Captured(window::Screenshot),
    CaptureWritten(Result<(), String>),
}

impl Carriage {
    fn atmosphere_is_moving(&self) -> bool {
        self.moving && self.environment.weather.cloud > 0.001
    }
    fn scenery_is_moving(&self) -> bool {
        self.moving
            && !self.scenic_stop.held()
            && !self.journey.stopped()
            && self.journey.phase != crate::journey::Phase::Ready
    }

    pub(crate) fn scene_frame(&self) -> crate::scene::SceneFrame {
        crate::scene::SceneFrame {
            distance: self.travel,
            london: self.london,
            hour: self.daylight.hour,
            sky: self.environment.sky(self.daylight.hour, self.daylight.days),
            weather: self.environment.weather,
            cloud_distance: self.environment.cloud_travel,
            speed: if self.scenery_is_moving() {
                self.speed as f32
            } else {
                0.
            },
            shading: self.shading_mode,
            rays: self.sun_rays,
        }
    }
    fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }
}
