//! The window: the sidebar, and the page it leads to.

use iced::widget::{button, column, container, row, text, Column, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use crate::icons::*;
use crate::message::*;
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::widgets::*;

pub mod detail;
pub mod events;
pub mod history;
pub mod layout;
pub mod overview;
pub mod processes;
pub mod settings;
pub mod widgets;

impl Digger {
    pub fn view(&self) -> Element<'_, Message> {
        let page = if self.show_settings {
            self.view_settings()
        } else {
            match self.tab {
                Tab::Processes => self.view_processes(),
                Tab::Overview => self.view_overview(),
                Tab::History => self.view_history(),
                Tab::EventLog => self.view_event_log(),
            }
        };
        let bg = self.pal.bg;
        container(row![self.view_sidebar(), page])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: Some(Background::Color(bg)),
                ..Default::default()
            })
            .into()
    }

    fn view_sidebar(&self) -> Element<'_, Message> {
        let p = self.pal;
        let t = self.t();
        let name = colony_ui::widgets::identity_button(
            &self.typo,
            crate::PROGRAM,
            24,
            self.show_settings,
            Message::ToggleSettings,
        );
        let events = (!self.event_log.is_empty()).then_some(self.event_log.len());
        let pages = Column::with_children(
            [
                (ICON_LIST, t.tab_processes, Tab::Processes, None),
                (ICON_LOAD, t.performance, Tab::Overview, None),
                (ICON_HISTORY, t.tab_history, Tab::History, None),
                (ICON_LOG, t.tab_events, Tab::EventLog, events),
            ]
            .map(|(icon, label, tab, count)| self.page_button(icon, label, tab, count)),
        )
        .spacing(SPACE_XS);

        let mut foot = column![].spacing(SPACE_LG);
        if let Some(message) = &self.status_message {
            foot = foot.push(
                text(message)
                    .size(self.typo.sz(11))
                    .font(self.typo.regular)
                    .color(p.yellow),
            );
        }
        if let Some(snap) = &self.current {
            let memory = 100.0 * snap.memory_used as f32 / snap.memory_total.max(1) as f32;
            foot = foot
                .push(self.meter(t.cpu, snap.cpu_usage_global, p.accent))
                .push(self.meter(t.memory, memory, p.green))
                .push(
                    text(format!(
                        "{} {}",
                        t.uptime,
                        format_duration(snap.uptime_secs)
                    ))
                    .size(self.typo.sz(11))
                    .font(self.typo.regular)
                    .color(p.label),
                );
        }

        let content = column![
            container(name).padding([0, 2]),
            pages,
            Space::new().height(Length::Fill),
            container(foot).padding([0, 8]),
        ]
        .spacing(SPACE_XL);
        container(content)
            .padding([16, 12])
            .width(Length::Fixed(196.0 * self.typo.scale))
            .height(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: Some(Background::Color(p.sidebar_bg)),
                ..Default::default()
            })
            .into()
    }

    fn page_button<'a>(
        &self,
        icon: &'a str,
        label: &'a str,
        tab: Tab,
        count: Option<usize>,
    ) -> Element<'a, Message> {
        let selected = self.tab == tab && !self.show_settings;
        let mut content = row![
            text(icon).size(self.typo.sz(13)).width(20),
            text(label)
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .width(Length::Fill),
        ]
        .spacing(SPACE_MD)
        .align_y(Alignment::Center);
        if let Some(count) = count {
            content = content.push(
                text(count.to_string())
                    .size(self.typo.sz(11))
                    .font(self.typo.regular),
            );
        }
        button(content)
            .on_press(Message::TabSelected(tab))
            .padding([10, 12])
            .width(Length::Fill)
            .style(colony_ui::widgets::selection_style(selected))
            .into()
    }

    /// A share of the computer in use, always in sight.
    fn meter<'a>(&self, label: &'a str, percent: f32, color: Color) -> Element<'a, Message> {
        let p = self.pal;
        column![
            row![
                text(label)
                    .size(self.typo.sz(12))
                    .font(self.typo.regular)
                    .color(p.label)
                    .width(Length::Fill),
                text(format!("{percent:.0} %"))
                    .size(self.typo.sz(12))
                    .font(self.typo.regular)
                    .color(p.text),
            ],
            thin_bar(percent, color, p.bar_bg, 5.0),
        ]
        .spacing(SPACE_SM)
        .into()
    }

    /// Shown until the first reading.
    pub(crate) fn waiting(&self) -> Element<'_, Message> {
        container(
            text(self.t().collecting_data)
                .size(self.typo.sz(14))
                .font(self.typo.regular)
                .color(self.pal.label),
        )
        .center(Length::Fill)
        .into()
    }
}

/// A card: what every group of the window lies on.
pub(crate) fn surface(background: Color, border: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
        },
        ..Default::default()
    }
}
