//! The carriage is the primary surface; its small task list belongs to the scene.
mod art;
mod composition;
mod development;
mod material;
mod notebook;
mod notes;
mod route_map;
mod scenery;
mod station;
mod verge;
pub use art::Artwork;

use crate::app::{Carriage, Message};
use iced::{
    Border, Color, Element, Fill, Font, Theme,
    theme::Palette,
    widget::{button, column, container, row, space, stack, text},
};

const INK: Color = iced::color!(0x242c30);
const MUTED: Color = iced::color!(0x64665e);
const WHITE: Color = iced::color!(0xf4efdf);
const BLUE: Color = iced::color!(0x214d53);
const ACCENT: Color = iced::color!(0xb79963);
const DISPLAY: Font = Font::with_name("Noto Serif");

pub fn theme() -> Theme {
    Theme::custom(
        "Quiet Carriage",
        Palette {
            background: BLUE,
            text: INK,
            primary: BLUE,
            success: iced::color!(0x269b74),
            danger: iced::color!(0xc75053),
            warning: ACCENT,
        },
    )
}

fn quiet_button(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                iced::color!(0x35666a)
            } else {
                iced::color!(0x243c41)
            }
            .into(),
        ),
        text_color: WHITE,
        border: Border {
            color: ACCENT,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..button::Style::default()
    }
}

pub fn view(app: &Carriage) -> Element<'_, Message> {
    let title = container(text("A Quiet Carriage").font(DISPLAY).size(18).color(WHITE))
        .padding([7, 10])
        .style(|_| container::Style {
            background: Some(INK.into()),
            border: Border {
                color: ACCENT,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        });
    let mut header = row![title, space::horizontal()]
        .spacing(8)
        .align_y(iced::Center);
    if app.dev {
        header = header.push(
            button(text(format!("Dev · {}", app.daylight.display())).size(11))
                .padding([9, 12])
                .on_press(Message::ToggleDevPanel)
                .style(quiet_button),
        );
    }

    if app.art.study.is_some() {
        header = header.push(
            container(
                text("COMPOSITION BLOCKOUT · not painted game art")
                    .size(11)
                    .color(WHITE),
            )
            .padding(8)
            .style(|_| container::Style {
                background: Some(INK.into()),
                ..Default::default()
            }),
        );
    }

    let bottom = row![
        notes::view(&app.tasks, &app.draft).map(|event| match event {
            notes::Event::DraftChanged(s) => Message::DraftChanged(s),
            notes::Event::AddTask => Message::AddTask,
            notes::Event::ToggleTask(i, done) => Message::ToggleTask(i, done),
        }),
        space::horizontal(),
        station::view(app)
    ]
    .align_y(iced::Bottom);
    let content = container(column![header, space::vertical(), bottom].spacing(12))
        .padding(20)
        .width(Fill)
        .height(Fill);
    let mut layers = stack![
        iced::widget::shader(material::Scene {
            art: &app.art,
            frame: app.scene_frame(),
        })
        .width(Fill)
        .height(Fill),
        content,
    ];
    if app.dev && app.dev_panel {
        layers = layers.push(
            container(development::view(app))
                .padding(iced::Padding {
                    top: 66.0,
                    right: 20.0,
                    bottom: 0.0,
                    left: 0.0,
                })
                .width(Fill)
                .height(Fill)
                .align_x(iced::Right),
        );
    }
    layers.into()
}
