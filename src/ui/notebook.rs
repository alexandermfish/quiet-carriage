//! Quiet, code-drawn stationery; cached independently of the moving landscape.
use iced::{
    Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::canvas::{self, Geometry},
};
pub struct Paper;
impl<Message> canvas::Program<Message> for Paper {
    type State = canvas::Cache;
    fn draw(
        &self,
        cache: &Self::State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        vec![cache.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), iced::color!(0xf4efdf));
            frame.fill_rectangle(
                Point::ORIGIN,
                Size::new(8.0, bounds.height),
                iced::color!(0x263c40),
            );
            for y in (63..bounds.height as usize).step_by(28) {
                frame.fill_rectangle(
                    Point::new(8.0, y as f32),
                    Size::new(bounds.width - 8.0, 1.0),
                    iced::color!(0xd9d6c5),
                );
            }
            frame.fill_rectangle(
                Point::new(30.0, 12.0),
                Size::new(1.0, bounds.height - 24.0),
                iced::color!(0xbd7762),
            );
            for y in [20.0, bounds.height - 20.0] {
                frame.fill_rectangle(
                    Point::new(14.0, y),
                    Size::new(5.0, 5.0),
                    iced::color!(0xb79963),
                );
            }
        })]
    }
}
