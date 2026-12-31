//! What the performance page says about one part of the computer.

use iced::widget::{column, container, row, text, Column, Row, Space};
use iced::{Alignment, Color, Element, Length};

use crate::icons::*;
use crate::message::*;
use crate::metrics::{DiskInfo, LivePoint, Snapshot};
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::widgets::*;

/// The height of the chart at the top of a part.
const CHART: f32 = 260.0;

impl Digger {
    /// The name of the part, what it is exactly, and its number of the moment.
    fn heading_of<'a>(
        &self,
        name: &'a str,
        about: impl ToString,
        value: String,
        color: Color,
    ) -> Element<'a, Message> {
        let p = self.pal;
        row![
            column![
                text(name)
                    .size(self.typo.sz(24))
                    .font(self.typo.bold)
                    .color(p.text),
                text(about.to_string())
                    .size(self.typo.sz(13))
                    .font(self.typo.regular)
                    .color(p.label),
            ]
            .spacing(SPACE_XS)
            .width(Length::Fill),
            text(value)
                .size(self.typo.sz(34))
                .font(self.typo.regular)
                .color(color),
        ]
        .align_y(Alignment::Center)
        .into()
    }

    fn chart(
        &self,
        series: Vec<(String, Color, Vec<f32>)>,
        y_max: f32,
        unit: &str,
    ) -> Element<'static, Message> {
        make_chart(ChartCfg {
            title: String::new(),
            series,
            y_min: 0.0,
            y_max,
            filled: true,
            height: CHART,
            unit: unit.into(),
            colors: self.chart_colors(),
        })
    }

    /// The last minutes of two rates in bytes, in the unit that suits them.
    fn rates(
        &self,
        first: (String, Color, fn(&LivePoint) -> u64),
        second: (String, Color, fn(&LivePoint) -> u64),
    ) -> Element<'static, Message> {
        let max = self
            .live_buffer
            .iter()
            .flat_map(|l| [first.2(l), second.2(l)])
            .max()
            .unwrap_or(0) as f32;
        let (by, unit) = if max >= 1024.0 * 1024.0 {
            (1024.0 * 1024.0, " MB/s")
        } else {
            (1024.0, " KB/s")
        };
        let series = [first, second].map(|(name, color, value)| {
            let data = self.live_buffer.iter().map(|l| value(l) as f32 / by);
            (name, color, data.collect())
        });
        self.chart(series.into(), (max / by * 1.15).max(1.0), unit)
    }

    /// The colour of a value, pulsing in red once it passes its alert.
    fn alert_color(&self, value: f32, threshold: f32, color: Color) -> Color {
        if value < threshold {
            return color;
        }
        Color {
            a: self.pulse_opacity(),
            ..self.pal.red
        }
    }

    // ─── CPU ──
    pub(crate) fn view_detail_cpu<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        let color = self.alert_color(self.anim_cpu, self.cpu_alert_threshold, p.accent);
        let data = self.live_buffer.iter().map(|l| l.cpu).collect();
        let load = snap.load_avg.map(|l| format!("{l:.2}")).join("  ");
        let mut about = vec![
            (
                t.base_speed,
                format!("{:.2} GHz", snap.cpu_frequency_mhz as f32 / 1000.0),
            ),
            (t.processes, snap.process_count.to_string()),
            (t.logical_cores, snap.cpu_core_count.to_string()),
            (t.uptime, format_duration(snap.uptime_secs)),
        ];
        // Windows has no such number.
        if snap.load_avg.iter().any(|l| *l > 0.0) {
            about.push((t.load_avg, load));
        }

        let columns = if self.anim_cores.len() > 8 { 4 } else { 2 };
        let cells = self.anim_cores.iter().enumerate().map(|(i, usage)| {
            row![
                text(i.to_string())
                    .size(self.typo.sz(12))
                    .font(self.typo.regular)
                    .color(p.label)
                    .width(22),
                thin_bar(*usage, gradient_color(usage / 100.0, &p), p.bar_bg, 6.0),
                container(
                    text(format!("{usage:.0} %"))
                        .size(self.typo.sz(12))
                        .font(self.typo.regular)
                        .color(p.text)
                )
                .align_right(48),
            ]
            .spacing(SPACE_SM)
            .align_y(Alignment::Center)
            .width(Length::Fill)
        });
        let cores = grid(cells.map(Into::into).collect(), columns);

        column![
            self.heading_of(
                t.cpu,
                &snap.cpu_name,
                format!("{:.0} %", self.anim_cpu),
                color
            ),
            card(
                "",
                self.chart(vec![(t.cpu.into(), color, data)], 100.0, "%"),
                &p,
                &self.typo
            ),
            card(t.per_core_usage, cores, &p, &self.typo),
            card("", facts(about, 4, &p, &self.typo), &p, &self.typo),
        ]
        .spacing(SPACE_LG)
        .into()
    }

    // ─── Memory ──
    pub(crate) fn view_detail_memory<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        let color = self.alert_color(self.anim_mem_pct, self.mem_alert_threshold, p.green);
        let data = self.live_buffer.iter().map(|l| l.mem_pct).collect();
        let free = snap.memory_total.saturating_sub(snap.memory_used);
        let mut about = vec![
            (t.in_use, format_bytes(snap.memory_used)),
            (t.available, format_bytes(free)),
            (t.total, format_bytes(snap.memory_total)),
        ];
        if snap.swap_total > 0 {
            about.push((
                t.swap,
                format!(
                    "{} / {}",
                    format_bytes(snap.swap_used),
                    format_bytes(snap.swap_total)
                ),
            ));
        }
        column![
            self.heading_of(
                t.memory,
                format_bytes(snap.memory_total),
                format!("{:.0} %", self.anim_mem_pct),
                color
            ),
            card(
                "",
                self.chart(vec![(t.memory.into(), color, data)], 100.0, "%"),
                &p,
                &self.typo
            ),
            card("", facts(about, 4, &p, &self.typo), &p, &self.typo),
        ]
        .spacing(SPACE_LG)
        .into()
    }

    // ─── Network ──
    pub(crate) fn view_detail_network<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        let total = snap.net_rx_bytes + snap.net_tx_bytes;
        let interfaces = snap.net_interfaces.iter().map(|i| {
            row![
                text(&i.name)
                    .size(self.typo.sz(13))
                    .font(self.typo.regular)
                    .color(p.text)
                    .width(Length::Fill),
                self.rate_text(ICON_ARROW_DOWN, i.rx_bytes, p.green),
                self.rate_text(ICON_ARROW_UP, i.tx_bytes, p.yellow),
            ]
            .spacing(SPACE_XL)
            .into()
        });
        column![
            self.heading_of(
                t.network,
                t.throughput,
                format!("{}/s", format_bytes(total)),
                p.yellow
            ),
            card(
                "",
                self.rates(
                    (t.receive.into(), p.green, |l| l.net_rx),
                    (t.send.into(), p.yellow, |l| l.net_tx)
                ),
                &p,
                &self.typo
            ),
            card(
                t.interfaces,
                Column::with_children(interfaces).spacing(SPACE_LG),
                &p,
                &self.typo
            ),
        ]
        .spacing(SPACE_LG)
        .into()
    }

    fn rate_text<'a>(&self, arrow: &'a str, bytes: u64, color: Color) -> Element<'a, Message> {
        let value = text(format!("{}/s", format_bytes(bytes)))
            .size(self.typo.sz(13))
            .font(self.typo.regular)
            .color(self.pal.text);
        container(
            row![text(arrow).size(self.typo.sz(11)).color(color), value]
                .spacing(SPACE_SM)
                .align_y(Alignment::Center),
        )
        .align_right(130)
        .into()
    }

    // ─── Disks ──
    pub(crate) fn view_detail_disk<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        let total = snap.disk_io.read_bytes + snap.disk_io.write_bytes;
        let disks = distinct(&snap.disks).into_iter().map(|d| {
            let used = d.total.saturating_sub(d.available);
            let share = 100.0 * used as f32 / d.total.max(1) as f32;
            let icon = if d.is_removable { ICON_USB } else { ICON_DISK };
            column![
                row![
                    text(icon).size(self.typo.sz(14)).color(p.cyan),
                    text(&d.mount)
                        .size(self.typo.sz(14))
                        .font(self.typo.regular)
                        .color(p.text),
                    text(format!("{}  {}", d.name, d.fs_type))
                        .size(self.typo.sz(12))
                        .font(self.typo.regular)
                        .color(p.label)
                        .width(Length::Fill),
                    text(format!(
                        "{} / {}",
                        format_bytes(used),
                        format_bytes(d.total)
                    ))
                    .size(self.typo.sz(13))
                    .font(self.typo.regular)
                    .color(p.text),
                ]
                .spacing(SPACE_LG)
                .align_y(Alignment::Center),
                thin_bar(share, gradient_color(share / 100.0, &p), p.bar_bg, 7.0),
            ]
            .spacing(SPACE_MD)
            .into()
        });
        column![
            self.heading_of(
                t.disk,
                t.io_throughput,
                format!("{}/s", format_bytes(total)),
                p.cyan
            ),
            card(
                "",
                self.rates(
                    (t.read.into(), p.cyan, |l| l.disk_read),
                    (t.write.into(), p.magenta, |l| l.disk_write)
                ),
                &p,
                &self.typo
            ),
            card(
                t.disk_drives,
                Column::with_children(disks).spacing(SPACE_XL),
                &p,
                &self.typo
            ),
        ]
        .spacing(SPACE_LG)
        .into()
    }

    // ─── Temperatures ──
    pub(crate) fn view_detail_temp<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        let mut sensors: Vec<_> = snap
            .temperatures
            .iter()
            .filter(|s| s.temp_c > -30.0)
            .collect();
        sensors.sort_by(|a, b| b.temp_c.total_cmp(&a.temp_c));
        let Some(hottest) = sensors.first() else {
            return column![self.heading_of(t.temperature, t.no_sensors, t.n_a.into(), p.label)]
                .into();
        };
        let title = self.heading_of(
            t.temperature,
            &hottest.label,
            format_temp(hottest.temp_c, self.temp_celsius),
            heat(hottest.temp_c, self),
        );
        let cells = sensors.iter().map(|s| {
            row![
                container(
                    text(&s.label)
                        .size(self.typo.sz(13))
                        .font(self.typo.regular)
                        .wrapping(text::Wrapping::None)
                        .color(p.text)
                )
                .width(Length::Fill)
                .clip(true),
                container(thin_bar(s.temp_c, heat(s.temp_c, self), p.bar_bg, 6.0)).width(90),
                container(
                    text(format_temp(s.temp_c, self.temp_celsius))
                        .size(self.typo.sz(13))
                        .font(self.typo.regular)
                        .color(p.text)
                )
                .align_right(56),
            ]
            .spacing(SPACE_LG)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
        });
        let list = grid(cells.collect(), 2);
        column![title, card(t.all_sensors, list, &p, &self.typo)]
            .spacing(SPACE_LG)
            .into()
    }

    // ─── Graphics ──
    pub(crate) fn view_detail_gpu<'a>(&'a self, snap: &'a Snapshot) -> Element<'a, Message> {
        let p = self.pal;
        let t = self.t();
        if snap.gpu.gpus.is_empty() {
            return column![self.heading_of(t.gpu, t.no_gpu, t.n_a.into(), p.label)].into();
        }
        let cards = snap.gpu.gpus.iter().map(|g| {
            let memory = 100.0 * g.memory_used as f32 / g.memory_total.max(1) as f32;
            let bars = column![
                self.share(t.utilization, g.utilization as f32, p.magenta),
                self.share(t.vram, memory, p.cyan),
            ]
            .spacing(SPACE_LG);
            let about = vec![
                (
                    t.vram,
                    format!(
                        "{} / {}",
                        format_bytes(g.memory_used),
                        format_bytes(g.memory_total)
                    ),
                ),
                (t.temperature, format_temp(g.temperature, self.temp_celsius)),
                (t.power, format!("{:.0} W", g.power_watts)),
            ];
            column![
                self.heading_of(t.gpu, &g.name, format!("{} %", g.utilization), p.magenta),
                card("", bars, &p, &self.typo),
                card("", facts(about, 3, &p, &self.typo), &p, &self.typo),
            ]
            .spacing(SPACE_LG)
            .into()
        });
        Column::with_children(cards).spacing(PAGE).into()
    }

    fn share<'a>(&self, label: &'a str, percent: f32, color: Color) -> Element<'a, Message> {
        let p = self.pal;
        let words = |s: String, c: Color| {
            text(s)
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .color(c)
        };
        column![
            row![
                words(label.into(), p.label).width(Length::Fill),
                words(format!("{percent:.0} %"), p.text),
            ],
            thin_bar(percent, color, p.bar_bg, 8.0),
        ]
        .spacing(SPACE_MD)
        .into()
    }
}

fn heat(celsius: f32, app: &Digger) -> Color {
    match celsius {
        c if c > 80.0 => app.pal.red,
        c if c > 60.0 => app.pal.yellow,
        _ => app.pal.green,
    }
}

/// One line for each disk: a disk mounted in several places, as Btrfs does with
/// its subvolumes, is shown once, at its shortest place.
fn distinct(disks: &[DiskInfo]) -> Vec<&DiskInfo> {
    let mut kept: Vec<&DiskInfo> = Vec::new();
    for disk in disks {
        match kept
            .iter_mut()
            .find(|k| k.name == disk.name && k.total == disk.total)
        {
            Some(k) if disk.mount.len() < k.mount.len() => *k = disk,
            Some(_) => {}
            None => kept.push(disk),
        }
    }
    kept
}

/// Cells in columns, read from top to bottom.
fn grid(cells: Vec<Element<'_, Message>>, columns: usize) -> Element<'_, Message> {
    let rows = cells.len().div_ceil(columns).max(1);
    let mut cells = cells.into_iter();
    let columns = (0..columns).map(|_| {
        let column: Vec<_> = cells.by_ref().take(rows).collect();
        if column.is_empty() {
            return Space::new().width(Length::Fill).into();
        }
        Column::with_children(column)
            .spacing(SPACE_LG)
            .width(Length::Fill)
            .into()
    });
    Row::with_children(columns).spacing(28.0).into()
}
