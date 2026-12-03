//! Notebook presentation owns no application state.
use super::{ACCENT, BLUE, DISPLAY, INK, MUTED, notebook, quiet_button};
use crate::notes::Todo;
use iced::{
    Border, Element, Fill,
    widget::{
        button, canvas, checkbox, column, container, row, scrollable, stack, text, text_input,
    },
};
#[derive(Debug, Clone)]
pub enum Event {
    DraftChanged(String),
    AddTask,
    ToggleTask(usize, bool),
}
pub fn view<'a>(tasks: &'a [Todo], draft: &'a str) -> Element<'a, Event> {
    let mut items = column![].spacing(12);
    if tasks.is_empty() {
        items = items.push(text("No tasks yet.").size(13).color(MUTED).line_height(1.5));
    }
    for (index, task) in tasks.iter().enumerate() {
        items = items.push(
            checkbox(task.done)
                .label(&task.text)
                .size(16)
                .spacing(10)
                .text_size(14)
                .on_toggle(move |done| Event::ToggleTask(index, done))
                .style(move |theme, status| {
                    let mut style = checkbox::primary(theme, status);
                    style.text_color = Some(if task.done { MUTED } else { INK });
                    style
                }),
        );
    }
    let list_content = container(
        column![
            row![text("JOURNEY NOTES").font(DISPLAY).size(14).color(INK),].align_y(iced::Center),
            scrollable(items).height(100),
            row![
                text_input("Add a small task…", draft)
                    .on_input(Event::DraftChanged)
                    .on_submit(Event::AddTask)
                    .size(13)
                    .padding(9)
                    .style(|_, status| iced::widget::text_input::Style {
                        background: iced::color!(0xf8f3e6).into(),
                        border: Border {
                            color: if matches!(
                                status,
                                iced::widget::text_input::Status::Focused { .. }
                            ) {
                                BLUE
                            } else {
                                ACCENT
                            },
                            width: 1.0,
                            radius: 0.0.into()
                        },
                        icon: MUTED,
                        placeholder: MUTED,
                        value: INK,
                        selection: iced::color!(0xd9d2b7),
                    }),
                button(text("+").size(19))
                    .padding([5, 12])
                    .on_press_maybe((!draft.trim().is_empty()).then_some(Event::AddTask))
                    .style(quiet_button),
            ]
            .spacing(7)
            .align_y(iced::Center),
            text("Temporary list · cleared when you close")
                .size(8)
                .color(MUTED),
        ]
        .spacing(8),
    )
    .width(300)
    .padding(iced::Padding {
        top: 15.0,
        right: 14.0,
        bottom: 14.0,
        left: 40.0,
    });
    let list = stack![
        canvas(notebook::Paper).width(Fill).height(Fill),
        list_content
    ]
    .width(300)
    .height(230);
    list.into()
}
