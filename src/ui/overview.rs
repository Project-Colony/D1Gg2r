//! Performance: the parts of the computer on the left, the chosen one beside.

use iced::widget::canvas::Canvas;
use iced::widget::{button, column, container, row, scrollable, text, Column};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use crate::gauge::Sparkline;
use crate::icons::*;
use crate::message::*;
use crate::metrics::LivePoint;
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::widgets::*;

impl Digger {
    pub(crate) fn view_overview(&self) -> Element<'_, Message> {
        let p = self.pal;
        let t = self.t();
        let Some(snap) = &self.current else {
            return self.waiting();
        };
        let points =
            |f: fn(&LivePoint) -> f32| -> Vec<f32> { self.live_buffer.iter().map(f).collect() };
        let hottest = snap
            .temperatures
            .iter()
            .map(|t| t.temp_c)
            .fold(f32::MIN, f32::max);
        let gpu = snap.gpu.gpus.first();
        let parts = Column::with_children([
            self.part(
                OverviewPanel::Cpu,
                ICON_CPU,
                t.cpu,
                format!("{:.0} %", self.anim_cpu),
                p.accent,
                points(|l| l.cpu),
            ),
            self.part(
                OverviewPanel::Memory,
                ICON_MEMORY,
                t.memory,
                format!("{:.0} %", self.anim_mem_pct),
                p.green,
                points(|l| l.mem_pct),
            ),
            self.part(
                OverviewPanel::Disk,
                ICON_DISK,
                t.disk,
                format!(
                    "{}/s",
                    format_bytes(snap.disk_io.read_bytes + snap.disk_io.write_bytes)
                ),
                p.cyan,
                points(|l| (l.disk_read + l.disk_write) as f32),
            ),
            self.part(
                OverviewPanel::Network,
                ICON_NETWORK,
                t.network,
                format!("{}/s", format_bytes(snap.net_rx_bytes + snap.net_tx_bytes)),
                p.yellow,
                points(|l| (l.net_rx + l.net_tx) as f32),
            ),
            self.part(
                OverviewPanel::Gpu,
                ICON_GPU,
                t.gpu,
                gpu.map_or(t.n_a.to_string(), |g| format!("{} %", g.utilization)),
                p.magenta,
                Vec::new(),
            ),
            self.part(
                OverviewPanel::Temperature,
                ICON_TEMP,
                t.temp,
                if hottest > f32::MIN {
                    format_temp(hottest, self.temp_celsius)
                } else {
                    t.n_a.to_string()
                },
                p.red,
                Vec::new(),
            ),
        ])
        .spacing(SPACE_MD)
        .width(Length::Fixed(220.0 * self.typo.scale));

        let detail = match self.overview_panel {
            OverviewPanel::Cpu => self.view_detail_cpu(snap),
            OverviewPanel::Memory => self.view_detail_memory(snap),
            OverviewPanel::Network => self.view_detail_network(snap),
            OverviewPanel::Disk => self.view_detail_disk(snap),
            OverviewPanel::Temperature => self.view_detail_temp(snap),
            OverviewPanel::Gpu => self.view_detail_gpu(snap),
        };
        row![
            scrollable(parts).direction(thin()).height(Length::Fill),
            scrollable(detail)
                .direction(thin())
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .spacing(PAGE)
        .padding(PAGE)
        .into()
    }

    /// One part of the computer: its name, how busy it is, and its last minutes.
    fn part<'a>(
        &self,
        panel: OverviewPanel,
        icon: &'a str,
        label: &'a str,
        value: String,
        color: Color,
        data: Vec<f32>,
    ) -> Element<'a, Message> {
        let p = self.pal;
        let selected = self.overview_panel == panel;
        let mut content = column![row![
            text(icon).size(self.typo.sz(13)).color(color).width(22),
            text(label)
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .color(p.text)
                .width(Length::Fill),
            text(value)
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .color(if selected { color } else { p.label }),
        ]
        .align_y(Alignment::Center)]
        .spacing(SPACE_MD);
        if data.len() > 1 {
            content = content.push(
                Canvas::new(Sparkline { data, color })
                    .width(Length::Fill)
                    .height(Length::Fixed(30.0)),
            );
        }
        button(container(content).width(Length::Fill))
            .on_press(Message::OverviewSection(panel))
            .padding([12, 14])
            .width(Length::Fill)
            .style(move |_: &Theme, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered if !selected => p.hover,
                    _ => p.panel_bg,
                })),
                text_color: p.text,
                border: Border {
                    color: if selected { color } else { p.border },
                    width: if selected { 1.5 } else { 1.0 },
                    radius: 12.0.into(),
                },
                ..Default::default()
            })
            .into()
    }
}
