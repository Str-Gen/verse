use super::*;
use layout::Geometry;
use rune::{
    Color, Cursor, Cx, El, Icon, ScrollSpec, Span, SurfaceFit, TextStyle, col, el, icon, row, text,
};
mod icons;
mod panels;
use icons::*;
pub const PACE: [&str; 3] = ["Comfortable", "Too slow", "Too fast"];
pub const FOLLOW: [&str; 3] = ["Easily", "Mostly", "Struggled"];

fn label(value: impl Into<String>, size: f32, color: Color) -> El {
    text(value.into())
        .font(TextStyle::new(size, 500.))
        .color(color)
}
fn caption(value: impl Into<String>, t: Theme) -> El {
    text(value.into())
        .font(TextStyle::new(12., 500.).mono())
        .color(t.muted)
}
fn button(key: &str, title: &str, t: Theme) -> El {
    row()
        .key(key)
        .role("button")
        .label(title)
        .focusable(true)
        .center()
        .gap(7.)
        .h(34.)
        .radius(8.)
        .hover_fill(t.ink.alpha(0.08))
        .press_fill(t.ink.alpha(0.15))
        .press_scale(0.97)
        .cursor(Cursor::Pointer)
}
fn tool(key: &str, title: &str, glyph: &'static Icon, t: Theme) -> El {
    button(key, title, t)
        .w(34.)
        .help(title)
        .child(icon(glyph, 18.).color(t.ink))
}
fn action(key: &str, title: &str, t: Theme) -> El {
    button(key, title, t)
        .px(12.)
        .fill(t.ink.alpha(0.065))
        .child(label(title, 13., t.ink))
}
fn primary(key: &str, title: &str, t: Theme) -> El {
    button(key, title, t)
        .px(14.)
        .fill(t.accent)
        .hover_fill(t.accent.mix(t.ink, 0.12))
        .press_fill(t.accent)
        .child(label(title, 13., t.bg))
}
fn rule(t: Theme) -> El {
    el().w_full().h(1.).fill(t.line)
}
fn toggle(key: &str, title: &str, checked: bool, t: Theme) -> El {
    button(key, title, t)
        .role("switch")
        .checked(checked)
        .w_full()
        .px(8.)
        .child(label(title, 13., t.ink).grow(1.))
        .child(
            el().size(29., 17.)
                .radius(9.)
                .fill(if checked { t.accent } else { t.line })
                .child(
                    el().key(format!("{key}-knob"))
                        .size(13., 13.)
                        .radius(7.)
                        .fill(if checked { t.bg } else { t.muted })
                        .absolute(if checked { 14. } else { 2. }, 2.)
                        .motion(rune::tok::motion::SNAPPY),
                ),
        )
}
fn stepper(name: &str, value: String, minus: fn(&mut State), plus: fn(&mut State), t: Theme) -> El {
    row()
        .w_full()
        .center_y()
        .pl(8.)
        .child(label(name, 13., t.ink).grow(1.))
        .child(
            tool(
                &format!("less-{name}"),
                &format!("Decrease {name}"),
                &MINUS,
                t,
            )
            .on_press(minus),
        )
        .child(row().w(54.).center().child(caption(value, t)))
        .child(
            tool(
                &format!("more-{name}"),
                &format!("Increase {name}"),
                &PLUS,
                t,
            )
            .on_press(plus),
        )
}
fn nav(s: &State, m: &Model, t: Theme, width: f32, h: f32) -> El {
    let mut list = col().key("chapters").w_full().gap(3.);
    let active = m.chapter_index();
    for (i, c) in m.metadata().chapters.iter().enumerate() {
        let on = active == i as i32;
        let fg = if on { t.selected } else { t.ink };
        list = list.child(
            button(&format!("chapter-{i}"), &c.title, t)
                .w_full()
                .px(9.)
                .h(37.)
                .fill(if on { t.selection } else { t.bg.alpha(0.) })
                .help_when_truncated(&c.title)
                .child(
                    caption(format!("{:02}", i + 1), t)
                        .color(if on { fg } else { t.muted })
                        .w(24.),
                )
                .child(label(&c.title, 13., fg).grow(1.).min_w(0.).truncate_fade())
                .on_press(move |s: &mut State| s.chapter(i)),
        );
    }
    if m.metadata().chapters.is_empty() {
        list = list.child(label("No chapters listed", 13., t.muted).px(8.));
    }
    let mut content = col()
        .w_full()
        .gap(9.)
        .px(14.)
        .py(12.)
        .child(caption("CONTENTS", t).px(8.))
        .child(list)
        .child(rule(t))
        .child(caption("READING", t).px(8.).mt(6.))
        .child(stepper(
            "Text size",
            format!("{} px", s.prefs.size),
            |s| s.resize(-1),
            |s| s.resize(1),
            t,
        ))
        .child(stepper(
            "Speed",
            format!("{}", m.speed),
            |s| s.speed(-25),
            |s| s.speed(25),
            t,
        ))
        .child(
            toggle("mono", "Monospace", s.prefs.mono, t)
                .on_press(|s: &mut State| s.display(|p| p.mono = !p.mono)),
        )
        .child(
            toggle("airy", "Extra line space", s.prefs.airy, t)
                .on_press(|s: &mut State| s.display(|p| p.airy = !p.airy)),
        )
        .child(
            toggle("notes", "Play footnotes", m.follow_notes, t).on_press(|s: &mut State| {
                if let Some(m) = s.model_mut() {
                    m.follow_notes = !m.follow_notes;
                }
                s.save();
            }),
        )
        .child(
            toggle("feedback", "Chapter feedback", m.feedback_enabled, t).on_press(
                |s: &mut State| {
                    if let Some(m) = s.model_mut() {
                        m.feedback_enabled = !m.feedback_enabled;
                    }
                    s.save();
                },
            ),
        )
        .child(rule(t))
        .child(caption("VOCABULARY", t).px(8.).mt(6.))
        .child(
            button("scope", "Change capture window", t)
                .w_full()
                .px(8.)
                .child(label("Capture", 13., t.ink).grow(1.))
                .child(label(
                    if s.prefs.sentences {
                        "3 sentences"
                    } else {
                        "5 seconds"
                    },
                    13.,
                    t.accent,
                ))
                .on_press(|s: &mut State| s.display(|p| p.sentences = !p.sentences)),
        );
    for (key, name, glyph, shortcut) in [
        ("words", "Word list", &WORD, "V"),
        ("history", "Feedback history", &HISTORY, ""),
        ("help", "Keyboard shortcuts", &HELP, "?"),
    ] {
        content = content.child(
            button(key, name, t)
                .w_full()
                .px(8.)
                .child(icon(glyph, 16.).color(t.muted))
                .child(label(name, 13., t.ink).grow(1.))
                .child(caption(shortcut, t))
                .on_press(move |s: &mut State| match key {
                    "words" => s.review(),
                    "history" => s.panel = Panel::History,
                    _ => s.panel = Panel::Help,
                }),
        );
    }
    col()
        .key("sidebar")
        .size(width, h)
        .absolute(0., 0.)
        .fill(t.panel)
        .child(
            row()
                .w_full()
                .h(68.)
                .px(19.)
                .gap(9.)
                .center_y()
                .child(icon(&BOOK, 23.).color(t.accent))
                .child(
                    text("Verse")
                        .font(TextStyle::new(19., 600.))
                        .color(t.ink)
                        .grow(1.),
                )
                .child(tool("open", "Open EPUB", &OPEN, t).on_press(State::picker))
                .child(
                    tool("hide", "Hide controls", &CLOSE, t)
                        .on_press(|s: &mut State| s.controls = false),
                ),
        )
        .child(
            col()
                .key("navigation")
                .w_full()
                .h(h - 68.)
                .scroll(ScrollSpec::default())
                .child(content),
        )
        .child(el().size(1., h).absolute(width - 1., 0.).fill(t.line))
}
fn image(s: &State, m: &Model, id: &str, alt: &str, t: Theme, width: f32, height: f32) -> El {
    let mut images = s.images.borrow_mut();
    let img = images.entry(id.to_owned()).or_insert_with(|| {
        let cache = s.cache.as_ref()?;
        let bytes = m.image_bytes(id).ok()?;
        Some(cache.load_scaled(bytes, 1600., 1.))
    });
    let container = el().size(width, height).center().role("img").label(alt);
    if let Some(img) = img
        && img.error().is_none()
    {
        let [w, h] = img.intrinsic_size().unwrap_or([width, height]);
        return container.child(
            el().size(width.min(w), height.min(h))
                .pixels_fit(img.pixels(), SurfaceFit::Fit),
        );
    }
    container.child(label(alt, 14., t.muted).wrap())
}
fn page(s: &State, m: &Model, t: Theme, g: Geometry, layout: &Layout, index: usize) -> El {
    let lines = layout.page(index);
    s.images.borrow_mut().retain(|id, _| {
        lines
            .iter()
            .any(|line| m.paragraphs[line.paragraph].image.as_ref() == Some(id))
    });
    let mut body = el().key("page").size(g.width, g.height).clip_rounded(0.);
    for line in lines {
        let p = &m.paragraphs[line.paragraph];
        let start = line.range.start;
        let key = format!("line-{start}");
        if let Some(id) = &p.image {
            body = body.child(
                image(
                    s,
                    m,
                    id,
                    p.alt.as_deref().unwrap_or("Illustration"),
                    t,
                    g.width,
                    line.height,
                )
                .absolute(0., line.y)
                .key(key)
                .on_press(move |s: &mut State| s.select(start)),
            );
            continue;
        }
        let mut spans = layout::spans(p, &line.range);
        for f in p.formats.iter().filter(|f| f.note.is_some()) {
            let from = f.range.start.max(start);
            let to = f.range.end.min(line.range.end);
            if from < to {
                spans.push(
                    Span::new(from - start, to - start)
                        .color(t.accent)
                        .underline(t.accent),
                );
            }
        }
        let a = m.current_byte().max(start);
        let b = m.current_byte_end().min(line.range.end);
        if a < b {
            spans.push(
                Span::new(a - start, b - start)
                    .bg(t.selection, 1.5)
                    .color(t.selected),
            );
        }
        let paragraph = line.paragraph;
        let len = line.range.len();
        let value = &m.plain_text[line.range.clone()];
        let item = text(value)
            .key(&key)
            .font(g.style(p.heading))
            .color(t.ink)
            .spans(spans)
            .span_radius(3.)
            .size(g.width, line.height)
            .absolute(0., line.y)
            .selectable(true)
            .cursor(Cursor::Text)
            .on_background_press(move |_: &mut State, tx: &mut Tx| {
                if let Some(point) = tx.press_point() {
                    tx.text_offset_at(
                        key.clone(),
                        point.window_x,
                        point.window_y,
                        move |s: &mut State, offset, _| {
                            let Some(offset) = offset else {
                                return;
                            };
                            let at = start + offset.min(len.saturating_sub(1));
                            if let Some(m) = s.model()
                                && let Some(p) = m.paragraphs.get(paragraph)
                                && let Some(note) = p
                                    .formats
                                    .iter()
                                    .find(|f| f.range.contains(&at))
                                    .and_then(|f| f.note.as_ref())
                            {
                                s.note = m.note_text(note);
                                s.panel = Panel::Note;
                            } else {
                                s.select(at);
                            }
                        },
                    );
                }
            });
        body = body.child(item);
    }
    body
}

fn focus(s: &State, m: &Model, t: Theme, w: f32, h: f32) -> El {
    let word = m.current_text();
    let size = (s.prefs.size as f32 * 2.7)
        .min((w - 52.) / rune::text::advance(&word, TextStyle::new(48., 400.).mono()).max(1.) * 48.)
        .max(13.);
    let progress = 1. - s.comfort.preparation_left(s.now) as f32 / 2000.;
    let shelf = 42. + (1. - progress) * 60.;
    col()
        .key("focus")
        .size(w, h)
        .center()
        .gap(16.)
        .child(
            text(word)
                .key("word")
                .font(TextStyle::new(size, 400.).mono())
                .color(t.ink)
                .max_w(w - 40.)
                .wrap(),
        )
        .child(el().size(shelf, 3.).radius(2.).fill(t.accent))
        .on_background_press(|s: &mut State| s.space())
}
fn footer(s: &State, m: &Model, t: Theme, w: f32, index: usize, total: usize) -> El {
    let left = if s.playback {
        tool("return", "Return to text", &BOOK, t).on_press(|s: &mut State| {
            s.pause(true);
            s.save();
        })
    } else {
        tool("menu", "Controls and contents", &PANEL, t)
            .on_press(|s: &mut State| s.controls = !s.controls)
    };
    let center = if s.playback {
        let status = if s.preparing {
            "Get ready"
        } else if m.playing {
            "Reading"
        } else {
            "Paused"
        };
        row()
            .center()
            .gap(12.)
            .child(caption(format!("{status}   {} WPM", m.speed), t))
            .child(tool("capture", "Capture words", &WORD, t).on_press(State::capture))
    } else {
        row()
            .center()
            .gap(7.)
            .child(tool("prev", "Previous page", &LEFT, t).on_press(|s: &mut State| s.turn(-1)))
            .child(caption(format!("{} / {}", index + 1, total), t))
            .child(tool("next", "Next page", &RIGHT, t).on_press(|s: &mut State| s.turn(1)))
    };
    let play = if m.playing {
        tool("pause", "Pause", &PAUSE, t).on_press(|s: &mut State| s.space())
    } else {
        tool("play", "Play selection", &PLAY, t).on_press(State::play)
    };
    let mut end = row()
        .w(if w > 500. { 132. } else { 38. })
        .gap(12.)
        .center_y();
    if w > 500. && !s.playback {
        end = end.child(caption(format!("{} WPM", m.speed), t));
    }
    end = end.child(play.fill(t.accent.alpha(0.16)));
    row()
        .key("footer")
        .size(w, 62.)
        .px(if w > 500. { 28. } else { 12. })
        .center_y()
        .child(left)
        .child(el().grow(1.))
        .child(end)
        .child(
            row()
                .size(w - 150., 62.)
                .absolute(75., 0.)
                .center()
                .child(center),
        )
}
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (window_w, window_h) = cx.window_size();
    let [top, right, bottom, left] = cx.safe_area();
    let w = (window_w - left - right).max(1.);
    let h = (window_h - top - bottom.max(cx.keyboard_inset())).max(1.);
    let t = s.theme.unwrap_or_else(|| Theme::fallback(cx.system_dark()));
    let mut root = el()
        .key("verse")
        .size(w, h)
        .absolute(left, top)
        .fill(t.bg)
        .on_drop_files(|s: &mut State, paths, _| {
            if let Some(path) = paths.first() {
                s.open(path.clone())
            }
        });
    if let Some(m) = s.model() {
        let side = if s.controls && w >= 790. {
            (w * 0.26).clamp(265., 310.)
        } else {
            0.
        };
        let width = w - side;
        let size = s.prefs.size as f32 * cx.system_text_scale().clamp(0.8, 2.);
        let g = Geometry {
            width: (width - if width > 550. { 96. } else { 40. })
                .min(size * if s.prefs.mono { 39. } else { 34. })
                .max(60.),
            height: (h - 144.).max(60.),
            size,
            mono: s.prefs.mono,
            leading: if s.prefs.airy { 1.85 } else { 1.54 },
        };
        let mut layout = s.layout.borrow_mut();
        if !s.playback {
            layout.update(m, g);
        }
        let index = layout.locate(s.fragment.unwrap_or_else(|| m.current_byte()));
        let mut stage = el().size(width, h).absolute(side, 0.);
        if s.playback {
            stage = stage.child(focus(s, m, t, width, h));
        } else {
            stage = stage.child(
                page(s, m, t, g, &layout, index).absolute(((width - g.width) * 0.5).round(), 74.),
            );
        }
        let progress = m.progress_percent() as f32;
        let mut head = row()
            .size(width, 60.)
            .absolute(0., 0.)
            .center_y()
            .px(if width > 500. { 32. } else { 20. })
            .gap(16.);
        if m.needs_recovery() {
            head = head
                .child(
                    action("review-recovery", "Review location", t)
                        .on_press(|s: &mut State| s.panel = Panel::Recovery),
                )
                .child(
                    action("replace", "Use selection", t)
                        .on_press(|s: &mut State| s.panel = Panel::Replace),
                );
        } else {
            head = head
                .child(
                    label(&m.title, 13., t.muted)
                        .grow(1.)
                        .min_w(0.)
                        .truncate_fade()
                        .help_when_truncated(&m.title),
                )
                .child(caption(format!("{progress:.0}%"), t));
        }
        stage = stage
            .child(head)
            .child(footer(s, m, t, width, index, layout.count()).absolute(0., h - 62.))
            .child(
                el().size(width, 2.)
                    .absolute(0., h - 2.)
                    .fill(t.line)
                    .child(el().size(width * progress / 100., 2.).fill(t.accent)),
            );
        root = root.child(stage);
        if s.controls {
            if side == 0. {
                root = root.child(
                    el().size(w, h)
                        .absolute(0., 0.)
                        .fill(t.bg.alpha(0.72))
                        .on_press(|s: &mut State| s.controls = false),
                );
            }
            root = root.child(nav(s, m, t, if side == 0. { w.min(330.) } else { side }, h));
        }
        if s.panel != Panel::Closed {
            root = root.child(panels::panel(s, m, t, w, h));
        }
    } else {
        root = root.child(
            col()
                .w_full()
                .h_full()
                .center()
                .gap(18.)
                .child(icon(&BOOK, 42.).color(t.accent))
                .child(label("Verse", 27., t.ink))
                .child(primary("open", "Open EPUB", t).on_press(State::picker)),
        );
    }
    if !s.notice.is_empty() {
        root = root.child(
            row().size(w, 54.).absolute(0., h - 124.).center().child(
                row()
                    .max_w(w - 32.)
                    .px(14.)
                    .py(9.)
                    .radius(9.)
                    .fill(t.ink)
                    .child(label(&s.notice, 13., t.bg).wrap()),
            ),
        );
    }
    if s.loading.is_some() {
        root = root.child(
            col()
                .key("loading")
                .w_full()
                .h_full()
                .absolute(0., 0.)
                .modal_trap()
                .center()
                .fill(t.bg.alpha(0.93))
                .gap(16.)
                .child(icon(&BOOK, 32.).color(t.accent))
                .child(label("Opening book…", 14., t.ink)),
        );
    }
    el().w_full().h_full().fill(t.bg).child(root)
}
