//! Immutable integration boundary. No UI toolkit, network client or application state.
pub use crate::environment::{Weather, astronomy::Sky};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    Window,
    #[default]
    Outside,
}
#[derive(Debug, Clone, Copy)]
pub struct SceneFrame {
    pub view: ViewMode,
    pub distance: f64,
    pub hour: f64,
    pub sky: Sky,
    pub weather: Weather,
    pub cloud_distance: f64,
    pub speed: f32,
    pub shading: u32,
    pub rays: bool,
}
