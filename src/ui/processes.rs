//! The processes: one line for each program, its processes under it.

use iced::widget::{
    button, column, container, image, row, scrollable, svg, text, text_input, Column, Space,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use crate::apps::Icon;
use crate::groups::{self, Group};
use crate::icons::*;
use crate::message::*;
use crate::metrics::ProcessInfo;
use crate::state::*;
use crate::ui::layout::*;
use crate::ui::surface;
use crate::ui::widgets::*;

/// The height of a line, before the text size.
const LINE: f32 = 40.0;
/// Of the columns that hold a number.
const NUMBER: f32 = 112.0;
const ICON: f32 = 22.0;

/// One line of the list as it is drawn.
enum Line<'a> {
    Program(Group<'a>),
    Process(&'a ProcessInfo),
}

/// The five numbers at the end of a line.
struct Numbers {
    cpu: f32,
    memory: u64,
    read: u64,
    write: u64,
}

impl Digger {
    /// The owner of the processes that are the user's.
    pub(crate) fn me() -> u32 {
        // SAFETY: getuid has no arguments, no side effects and cannot fail.
        #[cfg(unix)]
        return unsafe { libc::getuid() };
        // metrics.rs writes 0 for the user and 1 for the system there.
        #[cfg(not(unix))]
        0
    }

    fn lines<'a>(&'a self, processes: &'a [ProcessInfo]) -> (Vec<Line<'a>>, usize) {
        let needle = self.process_filter.trim().to_lowercase();
        let wanted = |g: &Group<'_>| {
            matches!(self.process_kind, ProcessKind::All) || self.process_kind == g.kind
        };
        let mut all = groups::group(processes, &self.apps, Self::me());
        all.retain(|g| wanted(g) && (needle.is_empty() || g.matches(&needle)));
        groups::sort(&mut all, self.process_sort, self.process_sort_asc);
        if self.picked.is_some() {
            groups::hold(&mut all, &self.held);
        }
        let count = all.iter().map(|g| g.members.len()).sum();
        let mut lines = Vec::new();
        for group in all {
            let open = group.members.len() > 1 && self.open_groups.contains(&group.key);
            let members = if open {
                group.members.clone()
            } else {
                Vec::new()
            };
            lines.push(Line::Program(group));
            lines.extend(members.into_iter().map(Line::Process));
        }
        (lines, count)
    }

    pub(crate) fn view_processes(&self) -> Element<'_, Message> {
        let p = self.pal;
        let t = self.t();
        let Some(snap) = &self.current else {
            return self.waiting();
        };
        let (lines, count) = self.lines(&snap.processes);

        let search = container(
            row![
                text(ICON_SEARCH).size(self.typo.sz(14)).color(p.label),
                text_input(t.search, &self.process_filter)
                    .on_input(Message::ProcessFilterChanged)
                    .size(self.typo.sz(14))
                    .font(self.typo.regular)
                    .padding(0)
                    .style(move |_: &Theme, _| text_input::Style {
                        background: Background::Color(Color::TRANSPARENT),
                        border: Border::default(),
                        icon: p.label,
                        placeholder: p.label,
                        value: p.text,
                        selection: Color { a: 0.3, ..p.accent },
                    })
            ]
            .spacing(SPACE_LG)
            .align_y(Alignment::Center),
        )
        .padding([11, 16])
        .width(Length::Fixed(360.0))
        .style(move |_: &Theme| surface(p.panel_bg, p.border, 12.0));

        let kinds = [
            (ProcessKind::All, t.all),
            (ProcessKind::Apps, t.applications),
            (ProcessKind::Background, t.background_processes),
            (ProcessKind::System, t.system),
        ];
        let chips = iced::widget::Row::with_children(kinds.map(|(kind, label)| {
            chip(
                label,
                self.process_kind == kind,
                Message::ShowProcesses(kind),
                &p,
                &self.typo,
            )
        }))
        .spacing(SPACE_MD);

        let toolbar = row![
            search,
            chips,
            Space::new().width(Length::Fill),
            text(format!("{count} {}", t.processes.to_lowercase()))
                .size(self.typo.sz(13))
                .font(self.typo.regular)
                .color(p.label),
        ]
        .spacing(SPACE_LG)
        .align_y(Alignment::Center);

        let head = container(
            row![
                self.heading(t.name, ProcessSort::Name, Length::Fill),
                self.heading(t.cpu, ProcessSort::Cpu, self.number_width()),
                self.heading(t.memory, ProcessSort::Memory, self.number_width()),
                self.heading(t.read, ProcessSort::Read, self.number_width()),
                self.heading(t.write, ProcessSort::Write, self.number_width()),
            ]
            .align_y(Alignment::Center),
        )
        .padding([4, 14]);

        // Only the lines in sight are built: a computer has several hundreds.
        let line = LINE * self.typo.scale;
        let (offset, height) = self.list_view;
        let first = ((offset / line) as usize)
            .saturating_sub(5)
            .min(lines.len());
        let last = (first + (height / line) as usize + 12).min(lines.len());
        let below = (lines.len() - last) as f32 * line;
        let mut rows = Column::new().push(Space::new().height(6.0 + first as f32 * line));
        for item in lines.iter().take(last).skip(first) {
            rows = rows.push(self.line(item, snap.memory_total));
        }
        let list = scrollable(rows.push(Space::new().height(below + 6.0)))
            .direction(thin())
            .on_scroll(|v| Message::ProcessesScrolled(v.absolute_offset().y, v.bounds().height))
            .height(Length::Fill)
            .width(Length::Fill);

        let table = container(column![head, rule(p.border), list])
            .height(Length::Fill)
            .clip(true)
            .style(move |_: &Theme| surface(p.panel_bg, p.border, 12.0));

        let mut page = column![toolbar, table].spacing(SPACE_LG);
        if let Some(bar) = self.picked_bar(&lines) {
            page = page.push(bar);
        }
        page.padding(PAGE).height(Length::Fill).into()
    }

    fn number_width(&self) -> Length {
        Length::Fixed(NUMBER * self.typo.scale)
    }

    fn heading<'a>(&self, label: &'a str, by: ProcessSort, width: Length) -> Element<'a, Message> {
        let p = self.pal;
        let sorted = self.process_sort == by;
        let arrow = if self.process_sort_asc {
            ICON_ARROW_UP
        } else {
            ICON_ARROW_DOWN
        };
        let mut content = row![text(label).size(self.typo.sz(12)).font(self.typo.regular)]
            .spacing(SPACE_SM)
            .align_y(Alignment::Center);
        if sorted {
            content = content.push(text(arrow).size(self.typo.sz(10)));
        }
        let content = if matches!(by, ProcessSort::Name) {
            container(content).width(Length::Fill)
        } else {
            container(content).align_right(Length::Fill)
        };
        button(content)
            .on_press(Message::SortBy(by))
            .width(width)
            .padding([7, 10])
            .style(move |_: &Theme, status| button::Style {
                background: matches!(status, button::Status::Hovered)
                    .then_some(Background::Color(p.hover)),
                text_color: if sorted { p.accent } else { p.label },
                border: Border::default().rounded(8),
                ..Default::default()
            })
            .into()
    }

    fn line<'a>(&self, line: &Line<'a>, memory_total: u64) -> Element<'a, Message> {
        let (name, numbers, picked) = match line {
            Line::Program(group) => {
                let many = group.members.len() > 1;
                let open = self.open_groups.contains(&group.key);
                let chevron: Element<Message> = if many {
                    let mark = if open {
                        ICON_CHEVRON_DOWN
                    } else {
                        ICON_CHEVRON_RIGHT
                    };
                    let color = self.pal.label;
                    button(text(mark).size(self.typo.sz(10)).color(color).center())
                        .on_press(Message::ToggleGroup(group.key.clone()))
                        .padding([6, 7])
                        .style(button::text)
                        .into()
                } else {
                    Space::new().into()
                };
                let mut label = row![text(group.title.clone())
                    .size(self.typo.sz(14))
                    .font(self.typo.regular)
                    .wrapping(text::Wrapping::None)
                    .color(self.pal.text)]
                .spacing(SPACE_MD)
                .align_y(Alignment::Center);
                if many {
                    label = label.push(
                        text(group.members.len().to_string())
                            .size(self.typo.sz(12))
                            .font(self.typo.regular)
                            .color(self.pal.label),
                    );
                }
                let name = row![
                    container(chevron).center_x(26),
                    self.icon(&group.program, &group.title),
                    label
                ]
                .spacing(SPACE_MD)
                .align_y(Alignment::Center);
                let numbers = Numbers {
                    cpu: group.cpu,
                    memory: group.memory,
                    read: group.read,
                    write: group.write,
                };
                let picked = match group.members.as_slice() {
                    [only] => Picked::Process(only.pid),
                    _ => Picked::Group(group.key.clone()),
                };
                (name, numbers, picked)
            }
            Line::Process(process) => {
                let name = row![
                    Space::new().width(26.0 + ICON + 2.0 * SPACE_MD),
                    text(process.name.clone())
                        .size(self.typo.sz(13))
                        .font(self.typo.regular)
                        .wrapping(text::Wrapping::None)
                        .color(self.pal.label),
                    text(format!("PID {}", process.pid))
                        .size(self.typo.sz(11))
                        .font(self.typo.regular)
                        .color(Color {
                            a: 0.7,
                            ..self.pal.label
                        }),
                ]
                .spacing(SPACE_MD)
                .align_y(Alignment::Center);
                let numbers = Numbers {
                    cpu: process.cpu_usage,
                    memory: process.memory_bytes,
                    read: process.disk_read,
                    write: process.disk_write,
                };
                (name, numbers, Picked::Process(process.pid))
            }
        };

        let p = self.pal;
        let chosen = self.picked.as_ref() == Some(&picked);
        let share = numbers.memory as f32 / memory_total.max(1) as f32;
        let content = row![
            container(name).width(Length::Fill).clip(true),
            self.number(format!("{:.1} %", numbers.cpu), numbers.cpu / 50.0, true),
            self.number(format_bytes(numbers.memory), share * 4.0, true),
            self.rate(numbers.read),
            self.rate(numbers.write),
        ]
        .align_y(Alignment::Center);
        let next = (!chosen).then_some(picked);
        button(container(content).center_y(Length::Fill))
            .on_press(Message::Pick(next))
            .height(Length::Fixed(LINE * self.typo.scale))
            .width(Length::Fill)
            .padding([0, 14])
            .style(move |_: &Theme, status| button::Style {
                background: match status {
                    _ if chosen => Some(Background::Color(p.selected)),
                    button::Status::Hovered => Some(Background::Color(p.hover)),
                    _ => None,
                },
                text_color: p.text,
                ..Default::default()
            })
            .into()
    }

    /// A number at the end of a line, on a tint that says how much it is.
    fn number<'a>(&self, value: String, heat: f32, strong: bool) -> Element<'a, Message> {
        let p = self.pal;
        let tint = Color {
            a: heat.clamp(0.0, 1.0).powf(0.7) * 0.42,
            ..p.accent
        };
        let color = if strong { p.text } else { p.label };
        container(
            container(
                text(value)
                    .size(self.typo.sz(13))
                    .font(self.typo.regular)
                    .color(color),
            )
            .align_right(Length::Fill)
            .padding([5, 10])
            .style(move |_: &Theme| container::Style {
                background: Some(Background::Color(tint)),
                border: Border::default().rounded(7),
                ..Default::default()
            }),
        )
        .padding([0, 2])
        .width(self.number_width())
        .into()
    }

    fn rate<'a>(&self, bytes: u64) -> Element<'a, Message> {
        if bytes == 0 {
            return self.number("0".into(), 0.0, false);
        }
        let heat = bytes as f32 / (200.0 * 1024.0 * 1024.0);
        self.number(format!("{}/s", format_bytes(bytes)), heat, true)
    }

    /// The icon of a program, else its first letter.
    fn icon<'a>(&self, program: &str, title: &str) -> Element<'a, Message> {
        let side = ICON * self.typo.scale;
        match self.apps.get(program).and_then(|a| a.icon.clone()) {
            Some(Icon::Raster(icon)) => image(icon).width(side).height(side).into(),
            Some(Icon::Vector(icon)) => svg(icon).width(side).height(side).into(),
            None => {
                let p = self.pal;
                let letter = title.chars().find(|c| c.is_alphanumeric()).unwrap_or('?');
                container(
                    text(letter.to_uppercase().to_string())
                        .size(self.typo.sz(11))
                        .font(self.typo.regular)
                        .color(p.label),
                )
                .center(side)
                .style(move |_: &Theme| container::Style {
                    background: Some(Background::Color(p.bar_bg)),
                    border: Border::default().rounded(6),
                    ..Default::default()
                })
                .into()
            }
        }
    }

    /// What was picked, and the button that ends it.
    fn picked_bar(&self, lines: &[Line<'_>]) -> Option<Element<'_, Message>> {
        let p = self.pal;
        let picked = self.picked.as_ref()?;
        let (title, about) = lines.iter().find_map(|line| match (line, picked) {
            (Line::Program(g), Picked::Group(key)) if g.key == *key => Some((
                g.title.clone(),
                format!("{} {}", g.members.len(), self.t().processes.to_lowercase()),
            )),
            (Line::Program(g), Picked::Process(pid)) => {
                let only = g.members.iter().find(|m| m.pid == *pid)?;
                Some((
                    g.title.clone(),
                    format!("PID {}  {}", pid, only.cmd.join(" ")),
                ))
            }
            _ => None,
        })?;
        let end = button(
            text(self.t().end_process)
                .size(self.typo.sz(13))
                .font(self.typo.regular),
        )
        .on_press(Message::EndPicked)
        .padding([9, 18])
        .style(move |_: &Theme, status| button::Style {
            background: Some(Background::Color(Color {
                a: match status {
                    button::Status::Hovered | button::Status::Pressed => 0.32,
                    _ => 0.18,
                },
                ..p.red
            })),
            text_color: p.red,
            border: Border::default().rounded(9),
            ..Default::default()
        });
        let bar = row![
            text(title)
                .size(self.typo.sz(14))
                .font(self.typo.regular)
                .color(p.text),
            container(
                text(about)
                    .size(self.typo.sz(12))
                    .font(self.typo.regular)
                    .wrapping(text::Wrapping::None)
                    .color(p.label)
            )
            .width(Length::Fill)
            .clip(true),
            end,
        ]
        .spacing(SPACE_XL)
        .align_y(Alignment::Center);
        Some(
            container(bar)
                .padding([10, 14])
                .style(move |_: &Theme| surface(p.panel_bg, p.border, 12.0))
                .into(),
        )
    }

    /// The keys of the programs, in the order they are shown.
    pub(crate) fn order(&self) -> Vec<String> {
        let Some(snap) = &self.current else {
            return Vec::new();
        };
        let (lines, _) = self.lines(&snap.processes);
        lines
            .into_iter()
            .filter_map(|line| match line {
                Line::Program(group) => Some(group.key),
                Line::Process(_) => None,
            })
            .collect()
    }

    /// The processes to end for what was picked.
    pub(crate) fn picked_pids(&self) -> Vec<u32> {
        match (&self.picked, &self.current) {
            (Some(Picked::Process(pid)), _) => vec![*pid],
            (Some(Picked::Group(key)), Some(snap)) => {
                groups::group(&snap.processes, &self.apps, Self::me())
                    .iter()
                    .find(|g| g.key == *key)
                    .map(Group::roots)
                    .unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }
}
