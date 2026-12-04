//! Only the destination and clock are permanent; plain controls expand above them.
use super::{INK, MUTED};
use crate::{
    app::{Carriage, Message},
    journey::Phase,
};
use iced::{
    Border, Color, Element, Theme,
    widget::{button, column, container, mouse_area, row, text, text_input},
};

pub fn view(app: &Carriage) -> Element<'_, Message> {
    let journey = &app.journey;
    let clock = if journey.phase == Phase::Decision {
        "DUE".into()
    } else {
        journey.display()
    };
    let destination = if journey.phase == Phase::Break {
        format!("{} · break", app.route.to.name)
    } else {
        app.route.to.name.clone()
    };
    let display = button(
        row![
            text(destination)
                .font(super::DISPLAY)
                .size(14)
                .color(iced::color!(0xe5e8d9)),
            iced::widget::space::horizontal(),
            text(clock)
                .size(23)
                .font(iced::Font::MONOSPACE)
                .color(iced::color!(0xffd17b)),
        ]
        .spacing(10)
        .align_y(iced::Center),
    )
    .width(250)
    .padding([9, 12])
    .on_press(Message::ToggleStationControls)
    .style(|_, status| button::Style {
        background: Some(iced::color!(0x242c30).into()),
        border: Border {
            color: if matches!(status, button::Status::Hovered) {
                iced::color!(0xb6a16d)
            } else {
                iced::color!(0xa28757)
            },
            width: 2.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    });
    let expanded = app.station_hovered || app.station_pinned || app.map_open;
    let mut panel = column![].spacing(0).width(250);
    if app.map_open {
        panel = panel.push(
            container(super::route_map::view(
                &app.route.from.name,
                &app.route.to.name,
                journey.progress(),
                app.scenic_stop.held(),
            ))
            .padding(10)
            .width(250)
            .style(|_| container::Style {
                background: Some(iced::color!(0xf4efdf).into()),
                border: Border {
                    color: iced::color!(0xb79963),
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        );
    }
    if expanded {
        let controls = match journey.phase {
            Phase::Decision => row![
                action("Stop · 5m break", Message::StopHere),
                action("Continue", Message::Depart)
            ],
            Phase::Ready | Phase::AtStation => row![action("Depart", Message::Depart)],
            _ => row![
                action(
                    if journey.running() {
                        "Pause timer"
                    } else {
                        "Resume timer"
                    },
                    Message::PauseTimer
                ),
                action("Cancel", Message::ResetTimer)
            ],
        }
        .spacing(5);
        let valid = app
            .duration_draft
            .parse::<u32>()
            .is_ok_and(|n| (1..=240).contains(&n));
        let status = if !valid {
            "Enter 1–240 minutes"
        } else {
            match journey.phase {
                Phase::Ready => "Ready to depart · leg minutes",
                Phase::Travelling => "ETA ±5m · next leg minutes",
                Phase::Decision => "Due · stop here or run through?",
                Phase::Break => "At platform · next leg minutes",
                Phase::AtStation => "Break over · depart when ready",
            }
        };
        let revisions = row![
            button(text("−").size(14))
                .padding([4, 10])
                .on_press_maybe(
                    (journey.phase != Phase::Break).then_some(Message::ReviseEstimate(-5))
                )
                .style(plain_button),
            button(text("+").size(14))
                .padding([4, 10])
                .on_press_maybe(
                    (journey.phase != Phase::Break).then_some(Message::ReviseEstimate(5))
                )
                .style(plain_button),
            text_input("min", &app.duration_draft)
                .size(12)
                .width(45)
                .padding(6)
                .on_input(Message::DurationChanged)
                .style(|_, _| text_input::Style {
                    background: Color::WHITE.into(),
                    border: Border {
                        color: iced::color!(0xb79963),
                        width: 1.0,
                        radius: 2.0.into()
                    },
                    icon: MUTED,
                    placeholder: MUTED,
                    value: INK,
                    selection: iced::color!(0xc6eafb),
                }),
            text("min").size(11).color(MUTED),
        ]
        .spacing(5)
        .align_y(iced::Center);
        panel = panel.push(
            container(
                column![
                    text(status).size(10).color(MUTED),
                    revisions,
                    controls,
                    row![
                        button(
                            text(if app.scenic_stop.requested() {
                                "Resume ride"
                            } else {
                                "Stop to look"
                            })
                            .size(11)
                        )
                        .padding([6, 9])
                        .on_press_maybe(
                            (journey.phase == Phase::Travelling && app.moving)
                                .then_some(Message::ToggleScenicStop)
                        )
                        .style(plain_button),
                        action(
                            if app.map_open {
                                "Close map · F4"
                            } else {
                                "Route map · F4"
                            },
                            Message::ToggleRouteMap
                        ),
                    ]
                    .spacing(5),
                    row![
                        action(
                            if app.moving {
                                "Pause scenery"
                            } else {
                                "Resume scenery"
                            },
                            Message::ToggleMotion
                        ),
                        action(
                            if app.station_pinned { "Unpin" } else { "Pin" },
                            Message::ToggleStationControls
                        )
                    ]
                    .spacing(5),
                ]
                .spacing(7),
            )
            .padding(10)
            .width(250)
            .style(|_| container::Style {
                background: Some(iced::color!(0xf4efdf).into()),
                border: Border {
                    color: iced::color!(0xb79963),
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        );
    }
    panel = panel.push(display);
    mouse_area(panel)
        .on_enter(Message::StationHover(true))
        .on_exit(Message::StationHover(false))
        .into()
}
fn action(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(11))
        .padding([6, 9])
        .on_press(message)
        .style(plain_button)
        .into()
}
fn plain_button(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                iced::color!(0xe4ddc7)
            } else {
                iced::color!(0xf8f3e6)
            }
            .into(),
        ),
        text_color: INK,
        border: Border {
            color: iced::color!(0xb79963),
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    }
}
