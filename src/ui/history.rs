//! The history tab.

use iced::widget::{column, container, row, scrollable, text, Row, Space};
use iced::{Element, Length};

use crate::message::*;
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::widgets::*;

impl Digger {
    pub(crate) fn view_history(&self) -> Element<'_, Message> {
        let p = &self.pal;
        let t = self.t();
        let cc = self.chart_colors();

        let ranges =
            Row::with_children(HISTORY_RANGES.iter().enumerate().map(|(i, (_, label))| {
                chip(
                    *label,
                    self.history_range_idx == i,
                    Message::HistoryRangeSelected(i),
                    p,
                    &self.typo,
                )
            }))
            .spacing(SPACE_MD);
        let bar = row![
            ranges,
            Space::new().width(Length::Fill),
            chip("CSV", false, Message::ExportCsv, p, &self.typo),
            chip("JSON", false, Message::ExportJson, p, &self.typo),
        ]
        .spacing(SPACE_MD);

        if self.history_points.is_empty() {
            let nothing = text(t.no_history_data)
                .size(self.typo.sz(14))
                .font(self.typo.regular)
                .color(p.label);
            return column![bar, container(nothing).center(Length::Fill)]
                .padding(PAGE)
                .into();
        }

        const MAX_PTS: usize = 600;

        let cpu_data = downsample(
            &self
                .history_points
                .iter()
                .map(|h| h.cpu)
                .collect::<Vec<_>>(),
            MAX_PTS,
        );
        let cpu_chart = make_chart(ChartCfg {
            title: String::new(),
            series: vec![(t.cpu.into(), p.accent, cpu_data)],
            y_min: 0.0,
            y_max: 100.0,
            filled: true,
            height: 170.0,
            unit: "%".into(),
            colors: cc,
        });

        let mem_data = downsample(
            &self
                .history_points
                .iter()
                .map(|h| {
                    if h.mem_total > 0 {
                        h.mem_used as f32 / h.mem_total as f32 * 100.0
                    } else {
                        0.0
                    }
                })
                .collect::<Vec<_>>(),
            MAX_PTS,
        );
        let mem_chart = make_chart(ChartCfg {
            title: String::new(),
            series: vec![(t.memory.into(), p.green, mem_data)],
            y_min: 0.0,
            y_max: 100.0,
            filled: true,
            height: 170.0,
            unit: "%".into(),
            colors: cc,
        });

        let rx_kb = downsample(
            &self
                .history_points
                .iter()
                .map(|h| h.net_rx as f32 / 1024.0)
                .collect::<Vec<_>>(),
            MAX_PTS,
        );
        let tx_kb = downsample(
            &self
                .history_points
                .iter()
                .map(|h| h.net_tx as f32 / 1024.0)
                .collect::<Vec<_>>(),
            MAX_PTS,
        );
        let hist_max_kb = rx_kb
            .iter()
            .chain(tx_kb.iter())
            .cloned()
            .fold(0.001f32, f32::max);
        let (h_rx, h_tx, h_unit, h_ymax) = if hist_max_kb >= 1024.0 {
            let rx_mb: Vec<f32> = rx_kb.iter().map(|v| v / 1024.0).collect();
            let tx_mb: Vec<f32> = tx_kb.iter().map(|v| v / 1024.0).collect();
            (rx_mb, tx_mb, " MB/s", hist_max_kb / 1024.0)
        } else {
            (rx_kb, tx_kb, " KB/s", hist_max_kb)
        };
        let net_chart = make_chart(ChartCfg {
            title: String::new(),
            series: vec![
                (t.receive.into(), p.green, h_rx),
                (t.send.into(), p.yellow, h_tx),
            ],
            y_min: 0.0,
            y_max: h_ymax,
            filled: true,
            height: 170.0,
            unit: h_unit.into(),
            colors: cc,
        });

        let content = column![
            card(t.cpu_history, cpu_chart, p, &self.typo),
            card(t.memory_history, mem_chart, p, &self.typo),
            card(t.network_history, net_chart, p, &self.typo),
        ]
        .spacing(SPACE_LG);
        column![
            bar,
            scrollable(content).direction(thin()).height(Length::Fill)
        ]
        .spacing(SPACE_LG)
        .padding(PAGE)
        .into()
    }
}
