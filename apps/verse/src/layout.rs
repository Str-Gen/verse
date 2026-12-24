//! Rune shapes the chapter once per width and type setting. Repack the resulting
//! lines on height changes and only mount the visible page.
use crate::model::{Model, Paragraph};
use rune::{
    Span, TextStyle,
    text::{RichLayoutOptions, measure_lines_styled},
};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq)]
pub struct Geometry {
    pub width: f32,
    pub height: f32,
    pub size: f32,
    pub mono: bool,
    pub leading: f32,
}
impl Geometry {
    pub fn style(self, heading: bool) -> TextStyle {
        let size = if heading { self.size * 1.36 } else { self.size };
        let style =
            TextStyle::new(size, if heading { 600. } else { 400. }).lh(self.line_height(heading));
        if self.mono { style.mono() } else { style }
    }
    fn line_height(self, heading: bool) -> f32 {
        (self.size * if heading { 1.86 } else { self.leading }).ceil()
    }
}
pub struct Line {
    pub range: Range<usize>,
    pub paragraph: usize,
    pub y: f32,
    pub height: f32,
}
#[derive(Default)]
pub struct Layout {
    key: Option<(u64, Geometry)>,
    pub lines: Vec<Line>,
    pages: Vec<usize>,
}
pub fn spans(p: &Paragraph, range: &Range<usize>) -> Vec<Span> {
    p.formats
        .iter()
        .filter_map(|f| {
            let start = range.start.max(f.range.start);
            let end = range.end.min(f.range.end);
            if start >= end {
                return None;
            }
            let mut span = Span::new(start - range.start, end - range.start);
            if f.bold {
                span = span.bold();
            }
            if f.italic {
                span = span.italic();
            }
            Some(span)
        })
        .collect()
}
impl Layout {
    pub fn update(&mut self, model: &Model, g: Geometry) {
        let key = (model.window_generation, g);
        if self.key == Some(key) {
            return;
        }
        if self.key.is_none_or(|(generation, old)| {
            generation != key.0
                || Geometry {
                    height: g.height,
                    ..old
                } != g
        }) {
            self.lines.clear();
            for (i, p) in model.paragraphs.iter().enumerate() {
                if p.image.is_some() {
                    self.lines.push(Line {
                        range: p.range.clone(),
                        paragraph: i,
                        y: 0.,
                        height: 0.,
                    });
                    continue;
                }
                let options = RichLayoutOptions::default().wrap_anywhere();
                let lines = measure_lines_styled(
                    &model.plain_text[p.range.clone()],
                    &spans(p, &p.range),
                    g.style(p.heading),
                    Some(g.width),
                    options,
                );
                for (range, _) in lines {
                    let start = p.range.start + range.start;
                    let end = p.range.start + range.end;
                    self.lines.push(Line {
                        range: start..end,
                        paragraph: i,
                        y: 0.,
                        height: g.line_height(p.heading),
                    });
                }
            }
        }
        self.key = Some(key);
        self.pages.clear();
        self.pages.push(0);
        let mut y = 0.;
        let mut previous = None;
        for i in 0..self.lines.len() {
            let line = &self.lines[i];
            let p = &model.paragraphs[line.paragraph];
            let gap = if previous == Some(line.paragraph) {
                0.
            } else {
                g.size * 0.82
            };
            let height = if let Some(id) = &p.image {
                let [w, h] = model
                    .image_dimensions
                    .get(id)
                    .copied()
                    .unwrap_or([640, 360]);
                let scale = (g.width / w.max(1) as f32)
                    .min(g.height / h.max(1) as f32)
                    .min(1.);
                (h as f32 * scale).max(1.)
            } else {
                line.height
            };
            let keep_next = p.heading
                && self.lines.get(i + 1).is_some_and(|next| {
                    next.paragraph != line.paragraph
                        && model.paragraphs[next.paragraph].image.is_none()
                });
            let need = if keep_next {
                height + g.size * 0.82 + g.line_height(false)
            } else {
                height
            };
            if y > 0. && y + gap + need > g.height {
                self.pages.push(i);
                y = 0.;
            }
            if y > 0. {
                y += gap;
            }
            previous = Some(line.paragraph);
            self.lines[i].height = height;
            self.lines[i].y = y;
            y += height;
        }
    }
    pub fn count(&self) -> usize {
        self.pages.len()
    }
    pub fn locate(&self, byte: usize) -> usize {
        self.pages
            .partition_point(|&i| self.lines.get(i).is_some_and(|l| l.range.start <= byte))
            .saturating_sub(1)
    }
    pub fn page(&self, page: usize) -> &[Line] {
        let Some(&start) = self.pages.get(page) else {
            return &[];
        };
        &self.lines[start
            ..self
                .pages
                .get(page + 1)
                .copied()
                .unwrap_or(self.lines.len())]
    }
}
