//! A small, optional two-stop diagram. It only observes focus-leg progress.
use super::{ACCENT, BLUE, INK, MUTED};
use crate::app::Message;
use iced::{
    Element, Fill, Point, Rectangle, Renderer, Theme, mouse,
    widget::{canvas, column, row, space, text},
};

pub fn view<'a>(from: &'a str, to: &'a str, progress: f32, held: bool) -> Element<'a, Message> {
    column![
        row![
            text(from).size(11).color(INK),
            space::horizontal(),
            text(to).size(11).color(INK),
        ],
        canvas::Canvas::new(Line { progress })
            .width(Fill)
            .height(26),
        text(if held {
            format!("{:.0}% of leg · stopped to look", progress * 100.0)
        } else {
            format!("{:.0}% of leg · F4 / Esc to close", progress * 100.0)
        })
        .size(10)
        .color(MUTED),
    ]
    .spacing(3)
    .into()
}

struct Line {
    progress: f32,
}

impl canvas::Program<Message> for Line {
    type State = ();

    fn draw(
        &self,
        _: &Self::State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let left = Point::new(7.0, 13.0);
        let right = Point::new(bounds.width - 7.0, 13.0);
        frame.stroke(
            &canvas::Path::line(left, right),
            canvas::Stroke::default().with_width(2.0).with_color(MUTED),
        );
        for point in [left, right] {
            frame.fill(&canvas::Path::circle(point, 4.0), INK);
        }
        let marker = Point::new(left.x + (right.x - left.x) * self.progress, left.y);
        frame.fill(&canvas::Path::circle(marker, 6.0), ACCENT);
        frame.fill(&canvas::Path::circle(marker, 3.0), BLUE);
        vec![frame.into_geometry()]
    }
}
