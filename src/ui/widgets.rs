//! Presentation helpers with no state of their own.
//!
//! Anything here takes what it needs as arguments, which is what makes it
//! reusable across the tabs rather than a method that happens to be free.

use iced::widget::canvas::Canvas;
use iced::widget::{button, column, container, progress_bar, row, text, Row};
use iced::{Background, Border, Color, Element, Length, Theme};

use crate::chart::{ChartColors, LineChart};
use crate::message::*;
use crate::theme::Palette;
use crate::ui::layout::*;

// ─── HELPER FUNCTIONS ────────────────────────────────────────────

/// A share from 0 to 100, as a slim bar.
pub(crate) fn thin_bar<'a>(
    percent: f32,
    color: Color,
    track: Color,
    girth: f32,
) -> Element<'a, Message> {
    progress_bar(0.0..=100.0, percent)
        .length(Length::Fill)
        .girth(girth)
        .style(move |_: &Theme| progress_bar::Style {
            background: Background::Color(track),
            bar: Background::Color(color),
            border: Border::default().rounded(girth / 2.0),
        })
        .into()
}

/// The scroll bar of every page.
pub(crate) fn thin() -> iced::widget::scrollable::Direction {
    let bar = iced::widget::scrollable::Scrollbar::new();
    iced::widget::scrollable::Direction::Vertical(bar.width(6).scroller_width(6))
}

/// A line across a card.
pub(crate) fn rule<'a>(color: Color) -> Element<'a, Message> {
    container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(1)
        .style(move |_: &Theme| container::Style {
            background: Some(Background::Color(color)),
            ..Default::default()
        })
        .into()
}

/// One choice among a few, side by side.
pub(crate) fn chip<'a>(
    label: impl text::IntoFragment<'a>,
    chosen: bool,
    message: Message,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'a, Message> {
    let p = *p;
    button(text(label).size(typo.sz(13)).font(typo.regular))
        .on_press(message)
        .padding([9, 16])
        .style(move |_: &Theme, status| button::Style {
            background: match status {
                _ if chosen => Some(Background::Color(p.accent)),
                button::Status::Hovered => Some(Background::Color(p.hover)),
                _ => None,
            },
            text_color: if chosen {
                colony_ui::contrast_on(p.accent)
            } else {
                p.label
            },
            border: Border {
                color: if chosen { p.accent } else { p.border },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}

/// A card with its title.
pub(crate) fn card<'a>(
    title: impl ToString,
    content: impl Into<Element<'a, Message>>,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'a, Message> {
    let p = *p;
    let title = title.to_string();
    let mut inside = column![].spacing(SPACE_LG);
    if !title.is_empty() {
        inside = inside.push(
            text(title)
                .size(typo.sz(13))
                .font(typo.regular)
                .color(p.label),
        );
    }
    container(inside.push(content))
        .width(Length::Fill)
        .padding([16, 18])
        .style(move |_: &Theme| crate::ui::surface(p.panel_bg, p.border, 12.0))
        .into()
}

/// A name and its value, on one line.
pub(crate) fn info_row<'a>(
    label: impl ToString,
    value: impl ToString,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'a, Message> {
    let words = |s: String, color: Color| text(s).size(typo.sz(13)).font(typo.regular).color(color);
    row![
        words(label.to_string(), p.label).width(200),
        words(value.to_string(), p.text),
    ]
    .spacing(SPACE_MD)
    .into()
}

/// Facts side by side: what it is, and under it how much.
pub(crate) fn facts<'a>(
    facts: Vec<(&'a str, String)>,
    columns: usize,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'a, Message> {
    let mut rows = Vec::new();
    let mut facts = facts.into_iter().peekable();
    while facts.peek().is_some() {
        let mut line = Row::new().spacing(SPACE_XL);
        for _ in 0..columns {
            line = line.push(match facts.next() {
                Some((label, value)) => container(
                    column![
                        text(label)
                            .size(typo.sz(12))
                            .font(typo.regular)
                            .color(p.label),
                        text(value)
                            .size(typo.sz(17))
                            .font(typo.regular)
                            .color(p.text),
                    ]
                    .spacing(SPACE_XS),
                )
                .width(Length::Fill),
                None => container(iced::widget::Space::new()).width(Length::Fill),
            });
        }
        rows.push(line.into());
    }
    iced::widget::Column::with_children(rows)
        .spacing(SPACE_XL)
        .into()
}

pub(crate) fn gradient_color(t: f32, p: &Palette) -> Color {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        let f = t * 2.0;
        Color::from_rgb(
            p.green.r + (p.yellow.r - p.green.r) * f,
            p.green.g + (p.yellow.g - p.green.g) * f,
            p.green.b + (p.yellow.b - p.green.b) * f,
        )
    } else {
        let f = (t - 0.5) * 2.0;
        Color::from_rgb(
            p.yellow.r + (p.red.r - p.yellow.r) * f,
            p.yellow.g + (p.red.g - p.yellow.g) * f,
            p.yellow.b + (p.red.b - p.yellow.b) * f,
        )
    }
}

pub(crate) fn format_temp(temp_c: f32, celsius: bool) -> String {
    if temp_c < -30.0 {
        "N/A".to_string()
    } else if celsius {
        format!("{:.0}\u{00b0}C", temp_c)
    } else {
        format!("{:.0}\u{00b0}F", temp_c * 9.0 / 5.0 + 32.0)
    }
}

pub(crate) struct ChartCfg {
    pub(crate) title: String,
    pub(crate) series: Vec<(String, Color, Vec<f32>)>,
    pub(crate) y_min: f32,
    pub(crate) y_max: f32,
    pub(crate) filled: bool,
    pub(crate) height: f32,
    pub(crate) unit: String,
    pub(crate) colors: ChartColors,
}

pub(crate) fn make_chart(cfg: ChartCfg) -> Element<'static, Message> {
    let chart = LineChart {
        series: cfg.series,
        y_min: cfg.y_min,
        y_max: cfg.y_max,
        title: cfg.title,
        filled: cfg.filled,
        unit: cfg.unit,
        colors: cfg.colors,
    };
    Canvas::new(chart)
        .width(Length::Fill)
        .height(Length::Fixed(cfg.height))
        .into()
}

pub(crate) fn settings_sidebar_item(
    label: impl ToString,
    target: SettingsPanel,
    current: SettingsPanel,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'static, Message> {
    let is_active = target == current;
    let accent = p.accent;
    let bg = if is_active {
        accent
    } else {
        Color::TRANSPARENT
    };
    let hover_bg = p.hover;
    // Colony fills the selected category with the accent and writes
    // text_primary on it. That pairing is below 4.5:1 on fifty-eight of the
    // fifty-nine themes and as low as 1.01:1 on Ayu Dark, so the fill stays and
    // the foreground comes from the helper colony-ui provides for exactly this.
    let on_accent = colony_ui::contrast_on(accent);
    let text_color = if is_active { on_accent } else { p.label };

    button(
        text(label.to_string())
            .size(typo.sz(13))
            .font(typo.regular)
            .color(text_color),
    )
    .on_press(Message::SettingsPanelSelected(target))
    .width(Length::Fill)
    .padding([10, 14])
    .style(move |_: &Theme, status| {
        let bg_final = match status {
            _ if is_active => accent,
            button::Status::Hovered => hover_bg,
            _ => bg,
        };
        button::Style {
            background: Some(Background::Color(bg_final)),
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_CONTROL.into(),
            },

            ..Default::default()
        }
    })
    .into()
}

pub(crate) fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.1} TiB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1} GiB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MiB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KiB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}

pub(crate) fn format_duration(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

pub(crate) fn downsample(data: &[f32], max_points: usize) -> Vec<f32> {
    let n = data.len();
    if n <= max_points {
        return data.to_vec();
    }
    let bucket_size = n as f64 / max_points as f64;
    let mut out = Vec::with_capacity(max_points);
    for i in 0..max_points {
        let start = (i as f64 * bucket_size) as usize;
        let end = (((i + 1) as f64 * bucket_size) as usize).min(n);
        let peak = data[start..end]
            .iter()
            .cloned()
            .fold(f32::NEG_INFINITY, f32::max);
        out.push(peak);
    }
    out
}

pub(crate) fn make_threshold_buttons<'a>(
    current: f32,
    options: &[f32],
    on_press: impl Fn(f32) -> Message + 'a,
    p: &Palette,
    typo: &colony_ui::Typography,
) -> Element<'a, Message> {
    let choices = options.iter().map(|value| {
        let chosen = (current - value).abs() < 0.5;
        chip(format!("{value:.0} %"), chosen, on_press(*value), p, typo)
    });
    Row::with_children(choices).spacing(SPACE_MD).into()
}
