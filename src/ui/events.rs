//! The events tab.

use iced::widget::{container, row, scrollable, text, Column};
use iced::{Alignment, Color, Element, Length};

use crate::message::*;
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::widgets::*;

impl Digger {
    pub(crate) fn view_event_log(&self) -> Element<'_, Message> {
        let p = self.pal;
        let t = self.t();
        let words = |s: String, color: Color| {
            text(s)
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .color(color)
        };
        if self.event_log.is_empty() {
            return container(words(t.no_events.into(), p.label))
                .center(Length::Fill)
                .into();
        }
        let lines = self.event_log.iter().rev().map(|event| {
            let color = match event.severity {
                EventSeverity::Info => p.green,
                EventSeverity::Warning => p.yellow,
                EventSeverity::Critical => p.red,
            };
            row![
                text(event.icon)
                    .size(self.typo.sz(13))
                    .color(color)
                    .width(22),
                words(event.message.clone(), p.text).width(Length::Fill),
                words(event.timestamp.to_string(), p.label),
            ]
            .spacing(SPACE_LG)
            .align_y(Alignment::Center)
            .padding([9, 0])
            .into()
        });
        let list = scrollable(Column::with_children(lines).padding([0, 6]))
            .direction(thin())
            .height(Length::Fill);
        container(card(t.event_log, list, &p, &self.typo))
            .padding(PAGE)
            .height(Length::Fill)
            .into()
    }
}
