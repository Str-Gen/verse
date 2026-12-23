use super::*;

fn prose(value: impl Into<String>, t: Theme) -> El {
    text(value.into())
        .w_full()
        .font(TextStyle::new(15., 400.).lh(23.))
        .color(t.ink)
        .wrap_anywhere()
        .selectable(true)
}
fn option(key: &str, title: &str, selected: bool, t: Theme) -> El {
    let fg = if selected { t.selected } else { t.ink };
    let mut b = button(key, title, t)
        .w_full()
        .px(10.)
        .fill(if selected { t.selection } else { t.panel })
        .child(label(title, 13., fg).grow(1.));
    if selected {
        b = b.child(icon(&CHECK, 15.).color(fg));
    }
    b
}
fn feedback(s: &State, m: &Model, t: Theme) -> El {
    let mut body = col()
        .w_full()
        .gap(6.)
        .child(prose(m.feedback_chapter(), t))
        .child(caption("How did the pace feel?", t).mt(10.));
    for (i, title) in PACE.iter().enumerate() {
        body = body.child(
            option(&format!("pace-{i}"), title, s.pace == i, t).on_press(move |s: &mut State| {
                s.pace = i;
                s.adjust = false;
            }),
        );
    }
    if s.pace != 0 {
        body = body.child(
            toggle(
                "adjust",
                if s.pace == 1 {
                    "Increase speed by 25 WPM"
                } else {
                    "Reduce speed by 25 WPM"
                },
                s.adjust,
                t,
            )
            .on_press(|s: &mut State| s.adjust = !s.adjust),
        );
    }
    body = body.child(caption("Could you follow along?", t).mt(10.));
    for (i, title) in FOLLOW.iter().enumerate() {
        body = body.child(
            option(&format!("follow-{i}"), title, s.understanding == i, t)
                .on_press(move |s: &mut State| s.understanding = i),
        );
    }
    body.child(
        row()
            .gap(8.)
            .mt(12.)
            .child(primary("save", "Save feedback", t).on_press(|s: &mut State| s.feedback(true)))
            .child(action("skip", "Skip", t).on_press(|s: &mut State| s.feedback(false))),
    )
}
fn help(t: Theme) -> El {
    let mut list = col().w_full().gap(14.);
    for (key, description) in [
        ("Space", "Hide controls, play or pause"),
        ("Esc", "Return to the page"),
        ("M", "Toggle controls"),
        ("←  →", "Previous or next page"),
        ("↑  ↓", "Select a word"),
        ("−  +", "Change text size"),
        ("[  ]", "Adjust speed by 25 WPM"),
        ("C", "Capture recent words during playback"),
        ("V", "Review words"),
        (
            if cfg!(target_os = "macos") {
                "⌘ O"
            } else {
                "Ctrl O"
            },
            "Open EPUB",
        ),
        ("?", "Keyboard shortcuts"),
    ] {
        list = list.child(
            row()
                .w_full()
                .gap(8.)
                .child(caption(key, t).color(t.accent).w(64.))
                .child(label(description, 14., t.ink).grow(1.).min_w(0.).wrap()),
        );
    }
    list
}
fn context(candidate: &Value) -> String {
    candidate["sentence"]
        .as_str()
        .filter(|v| !v.is_empty())
        .or_else(|| candidate["context"].as_str())
        .unwrap_or_default()
        .into()
}
fn practice(s: &State, index: usize, t: Theme) -> El {
    let [easy, hard, skip] = s.words.scores;
    let mut body = col().w_full().gap(14.).child(caption(
        format!("Easy {easy}    Hard {hard}    Skipped {skip}"),
        t,
    ));
    if let Some(word) = s.words.list("words").get(index) {
        let name = word["word"].as_str().unwrap_or_default().to_owned();
        let visible = s.now < s.words.flash_until || s.words.definition.is_some();
        body = body.child(
            row()
                .w_full()
                .center()
                .py(26.)
                .child(label(if visible { &name } else { "•••" }, 30., t.ink).wrap_anywhere()),
        );
        if let Some(def) = &s.words.definition {
            body = body
                .child(prose(context(&word["candidate"]), t))
                .child(prose(def, t));
        } else {
            body = body.child(
                action("reveal", "Reveal context and definition", t).on_press(
                    move |s: &mut State| s.request(json!({"action":"definition","word":name})),
                ),
            );
        }
        for (i, title) in ["Comfortable", "Difficult", "Skip"].iter().enumerate() {
            body = body.child(action(&format!("score-{i}"), title, t).on_press(
                move |s: &mut State| {
                    s.words.scores[i] += 1;
                    s.words
                        .card(index + 1, s.now, s.model().map_or(350, |m| m.speed));
                },
            ));
        }
    } else {
        body = body.child(prose("Session complete", t));
    }
    body.child(action("back", "Back to word list", t).on_press(State::review))
}
fn words(s: &State, t: Theme) -> El {
    let mut body = col().w_full().gap(12.);
    if s.words.busy > 0 {
        body = body.child(caption("Working…", t));
    }
    if let Some(index) = s.words.practice {
        return body.child(practice(s, index, t));
    }
    if let Some(def) = &s.words.definition {
        return body
            .child(
                action("back", "Back to word list", t)
                    .on_press(|s: &mut State| s.words.definition = None),
            )
            .child(prose(def, t));
    }
    let captures = s.words.list("captures");
    let count = s.words.list("words").len();
    body = body.child(caption(
        format!("{} captures   ·   {count} saved words", captures.len()),
        t,
    ));
    if count > 0 {
        body = body.child(primary("practice", "Practice recognition", t).on_press(
            |s: &mut State| {
                s.words.scores = [0; 3];
                s.words.card(0, s.now, s.model().map_or(350, |m| m.speed));
            },
        ));
    }
    if captures.is_empty() && s.words.busy == 0 {
        body=body.child(prose("Press C during playback to save the words you just saw. You can change the capture window in the sidebar.",t));
    }
    for (i, capture) in captures
        .iter()
        .enumerate()
        .filter(|(_, v)| v["status"] != "ranked")
    {
        body = body.child(prose(
            capture["error"]
                .as_str()
                .filter(|v| !v.is_empty())
                .unwrap_or("Ranking captured words…"),
            t,
        ));
        if capture["status"] != "ranking" {
            let id = capture["id"].clone();
            body =
                body.child(action(&format!("retry-{i}"), "Retry ranking", t).on_press(
                    move |s: &mut State| s.request(json!({"action":"retry","capture":id})),
                ));
        }
    }
    for (i, item) in s.words.list("suggestions").iter().enumerate() {
        let candidate = &item["candidate"];
        let word = candidate["word"].as_str().unwrap_or_default().to_owned();
        body = body
            .child(rule(t))
            .child(label(&word, 18., t.accent))
            .child(prose(context(candidate), t));
        for (choice, title) in [
            ("unfamiliar", "Unfamiliar"),
            ("recognition", "Slow to recognize"),
            ("dismissed", "Dismiss"),
        ] {
            let request = json!({"action":"feedback","capture":item["capture"],"candidate":item["candidate_index"],"choice":choice});
            body = body.child(
                option(
                    &format!("choice-{i}-{choice}"),
                    title,
                    item["choice"] == choice,
                    t,
                )
                .on_press(move |s: &mut State| s.request(request.clone())),
            );
        }
        body = body.child(
            action(&format!("define-{i}"), "See definition", t).on_press(move |s: &mut State| {
                s.request(json!({"action":"definition","word":word}))
            }),
        );
    }
    body
}

pub fn panel(s: &State, m: &Model, t: Theme, w: f32, h: f32) -> El {
    let (title,body)=match s.panel{
        Panel::Help=>("Keyboard shortcuts",help(t)),
        Panel::Note=>("Footnote",prose(&s.note,t)),
        Panel::History=>("Feedback history",col().w_full().gap(18.).child(prose(m.history_text(),t)).child(action("clear","Clear history",t).on_press(|s:&mut State|{
            if let Some(m)=s.model_mut(){m.clear_history();}s.save();
        }))),
        Panel::Words=>(if s.words.practice.is_some(){"Recognition practice"}else{"Word list"},words(s,t)),
        Panel::Feedback=>("Chapter complete",feedback(s,m,t)),
        Panel::Recovery=>{
            let mut body=col().w_full().gap(16.).child(prose("This edition has changed. Your previous position stays saved until you confirm a location.",t));
            if let Some(description)=m.recovery_description(){
                body=body.child(prose(description,t)).child(primary("confirm","Resume here",t).on_press(|s:&mut State|s.recover(false)));
            }
            ("Review location",body.child(action("choose","Choose a passage",t).on_press(|s:&mut State|{s.controls=false;s.close_panel();})))
        }
        Panel::Replace=>("Replace saved position?",col().w_full().gap(16.)
            .child(prose(format!("Save the selection “{}” in this edition and replace your previous position?",m.current_text()),t))
            .child(primary("confirm","Replace position",t).on_press(|s:&mut State|s.recover(true)))),
        Panel::Closed=>return el(),
    };
    let width = (w - 32.).min(if s.panel == Panel::Words { 620. } else { 460. });
    let max_height = (h - 48.).min(690.);
    let key = if s.words.definition.is_some() {
        "definition"
    } else if s.words.practice.is_some() {
        "practice-list"
    } else {
        "dialog-scroll"
    };
    let dialog = col()
        .key("dialog")
        .role("dialog")
        .label(title)
        .modal(true, State::close_panel)
        .w(width)
        .max_h(max_height)
        .radius(16.)
        .fill(t.bg)
        .border(1., t.line)
        .child(
            row()
                .w_full()
                .h(66.)
                .center_y()
                .pl(24.)
                .pr(14.)
                .child(label(title, 18., t.ink).grow(1.))
                .child(tool("close-dialog", "Close", &CLOSE, t).on_press(State::close_panel)),
        )
        .child(
            col()
                .key(key)
                .w_full()
                .max_h(max_height - 66.)
                .scroll(ScrollSpec::default())
                .child(col().w_full().px(24.).pb(24.).child(body)),
        );
    el().key("shade")
        .size(w, h)
        .absolute(0., 0.)
        .center()
        .fill(Color {
            a: 0.38,
            ..Default::default()
        })
        .child(dialog)
}
