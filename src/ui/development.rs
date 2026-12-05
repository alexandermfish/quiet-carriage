//! Three compact development tabs keep renderer controls out of the main scene.
use super::{INK, MUTED, quiet_button};
use crate::app::{Carriage, Message};
use iced::{
    Border, Element,
    widget::{button, column, container, row, slider, text},
};
fn action(label: impl Into<String>, message: Message) -> Element<'static, Message> {
    button(text(label.into()).size(11))
        .padding([6, 8])
        .on_press(message)
        .style(quiet_button)
        .into()
}
pub fn view(app: &Carriage) -> Element<'_, Message> {
    let mut body = column![
        row![
            text("DEVELOPMENT").size(11),
            iced::widget::space::horizontal(),
            action("×", Message::ToggleDevPanel)
        ]
        .align_y(iced::Center),
        row![
            action("World", Message::SetDebugTab(0)),
            action("Weather", Message::SetDebugTab(1)),
            action("Render", Message::SetDebugTab(2))
        ]
        .spacing(4)
    ]
    .spacing(8);
    match app.debug_tab {
        0 => {
            let sky = app.environment.sky(app.daylight.hour, app.daylight.days);
            body = body
                .push(action(app.environment.anchor.label(), Message::CycleAnchor))
                .push(
                    text(format!(
                        "{} · {} · {:.0}×",
                        app.environment.date + chrono::Duration::days(app.daylight.days),
                        app.daylight.display(),
                        app.daylight.rate
                    ))
                    .size(12),
                )
                .push(
                    slider(0.0..=23.99, app.daylight.hour as f32, |h| {
                        Message::SetDayHour(h as f64)
                    })
                    .step(0.05_f32),
                );
            let mut rates = row![].spacing(3);
            for (label, rate) in [
                ("Freeze", 0.),
                ("1×", 1.),
                ("60×", 60.),
                ("600×", 600.),
                ("3600×", 3600.),
            ] {
                rates = rates.push(action(label, Message::SetDayRate(rate)));
            }
            body = body
                .push(rates)
                .push(
                    text(format!(
                        "Daylight ~{:.1}h · moon {:.0}%",
                        sky.daylight_hours,
                        sky.phase * 100.
                    ))
                    .size(11),
                )
                .push(
                    text("3600× = 24s/day · ETA stays independent")
                        .size(10)
                        .color(MUTED),
                );
        }
        1 => {
            body = body
                .push(text(app.environment.anchor.label()).size(12))
                .push(text(app.environment.status()).size(10).color(MUTED))
                .push(
                    text(format!(
                        "Cloud {:.0}% · precip {:.2} · wind {:.1}m/s",
                        app.environment.weather.cloud * 100.,
                        app.environment.weather.rain,
                        app.environment.weather.wind
                    ))
                    .size(11),
                )
                .push(action("Cycle preview weather", Message::CycleWeather));
            if app.environment.anchor != crate::environment::Anchor::Preview
                && !app.environment.loading
            {
                body = body.push(action("Refresh real weather", Message::RefreshWeather));
            }
            body=body.push(text("Weather data: Open-Meteo.com (CC BY 4.0)\nLive snapshots refresh every 15 minutes.\nPreview time does not forecast future weather.").size(10).color(MUTED));
        }
        _ => {
            body = body
                .push(action(app.motion_style.label(), Message::CycleMotionStyle))
                .push(action(
                    [
                        "Pace: gentle · 1.2×",
                        "Pace: cruising · 2.4×",
                        "Pace: swift · 3.2×",
                    ][app.pace],
                    Message::CyclePace,
                ))
                .push(action(
                    [
                        "View: lit materials",
                        "View: surface normals",
                        "View: base colour",
                        "View: light masks",
                    ][app.shading_mode as usize],
                    Message::CycleShading,
                ))
                .push(action(
                    if app.sun_rays {
                        "Sun shafts: on"
                    } else {
                        "Sun shafts: off"
                    },
                    Message::ToggleSunRays,
                ))
                .push(action(
                    if app.moving {
                        "Pause scenery"
                    } else {
                        "Resume scenery"
                    },
                    Message::ToggleMotion,
                ));
        }
    }
    body = body.push(
        text("F3 hides panel · daylight keeps playing")
            .size(10)
            .color(MUTED),
    );
    container(body)
        .padding(12)
        .width(290)
        .style(|_| container::Style {
            background: Some(iced::color!(0xf5f7f4).into()),
            text_color: Some(INK),
            border: Border {
                color: iced::color!(0xb9c7c9),
                width: 1.,
                radius: 2.0.into(),
            },
            ..Default::default()
        })
        .into()
}
