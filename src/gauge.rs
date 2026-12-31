//! The small charts of the performance page.

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme};

/// A tiny sparkline drawn via iced Canvas (for sidebar).
#[derive(Debug, Clone)]
pub struct Sparkline {
    pub data: Vec<f32>,
    pub color: Color,
}

impl<Message: 'static> canvas::Program<Message> for Sparkline {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        if self.data.len() < 2 {
            return vec![frame.into_geometry()];
        }

        let n = self.data.len();
        let max_val = self.data.iter().cloned().fold(1.0_f32, f32::max);
        let min_val = self.data.iter().cloned().fold(0.0_f32, f32::min);
        let range = (max_val - min_val).max(0.01);

        let w = bounds.width;
        let h = bounds.height;
        let pad = 1.0;

        // Filled area
        let mut fill_builder = canvas::path::Builder::new();
        fill_builder.move_to(Point::new(0.0, h));
        for (i, &val) in self.data.iter().enumerate() {
            let x = (i as f32 / (n - 1) as f32) * w;
            let y = pad + (h - 2.0 * pad) * (1.0 - (val - min_val) / range);
            fill_builder.line_to(Point::new(x, y));
        }
        fill_builder.line_to(Point::new(w, h));
        fill_builder.close();
        let fill_path = fill_builder.build();
        let fill_color = Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.15);
        frame.fill(&fill_path, fill_color);

        // Line
        let mut builder = canvas::path::Builder::new();
        for (i, &val) in self.data.iter().enumerate() {
            let x = (i as f32 / (n - 1) as f32) * w;
            let y = pad + (h - 2.0 * pad) * (1.0 - (val - min_val) / range);
            if i == 0 {
                builder.move_to(Point::new(x, y));
            } else {
                builder.line_to(Point::new(x, y));
            }
        }
        let path = builder.build();
        frame.stroke(
            &path,
            Stroke::default().with_color(self.color).with_width(1.2),
        );

        vec![frame.into_geometry()]
    }
}
