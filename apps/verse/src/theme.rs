use rune::{Color, color::hex};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub bg: Color,
    pub ink: Color,
    pub accent: Color,
    pub selection: Color,
    pub selected: Color,
    pub muted: Color,
    pub line: Color,
    pub panel: Color,
}

fn contrast(a: Color, b: Color) -> f32 {
    let l = |v: Color| 0.2126 * v.r + 0.7152 * v.g + 0.0722 * v.b + 0.05;
    let ratio = l(a) / l(b);
    ratio.max(1. / ratio)
}

fn legible(mut ink: Color, bg: Color) -> Color {
    let black = Color {
        a: 1.,
        ..Default::default()
    };
    let white = Color {
        r: 1.,
        g: 1.,
        b: 1.,
        a: 1.,
    };
    let towards = if contrast(black, bg) > contrast(white, bg) {
        black
    } else {
        white
    };
    for _ in 0..15 {
        if contrast(ink, bg) >= 4.5 {
            return ink;
        }
        ink = ink.mix(towards, 0.2);
    }
    towards
}

impl Theme {
    pub fn fallback(dark: bool) -> Self {
        let config = if dark {
            include_str!("../fixtures/theme-dark.toml")
        } else {
            include_str!("../fixtures/theme-light.toml")
        };
        Self::parse(config).unwrap_or_else(|| unreachable!("built-in palette"))
    }
    fn parse(config: &str) -> Option<Self> {
        let get = |key: &str| {
            config.lines().find_map(|line| {
                let (name, value) = line.split_once('=')?;
                if name.trim() != key {
                    return None;
                }
                let literal = value.trim().trim_start_matches(['"', '\'']).get(..7)?;
                literal.starts_with('#').then(|| hex(literal)).flatten()
            })
        };
        let bg = get("background")?;
        let ink = legible(get("foreground")?, bg);
        let accent = legible(
            get("accent")
                .or_else(|| get("blue"))
                .or_else(|| get("color4"))
                .unwrap_or(ink),
            bg,
        );
        let selection = get("selection").unwrap_or_else(|| bg.mix(accent, 0.24));
        Some(Self {
            bg,
            ink,
            accent,
            selection,
            selected: legible(get("selection_foreground").unwrap_or(ink), selection),
            muted: legible(bg.mix(ink, 0.7), bg),
            line: bg.mix(ink, 0.18),
            panel: bg.mix(ink, 0.05),
        })
    }
}
pub fn path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("READER_THEME_FILE") {
        return Some(path.into());
    }
    if !cfg!(target_os = "linux") {
        return None;
    }
    let home = std::env::home_dir()?;
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state"));
    let current = state.join("omarchy/current/theme/colors.toml");
    let older = home.join(".config/omarchy/current/theme/colors.toml");
    Some(if !current.exists() && older.exists() {
        older
    } else {
        current
    })
}
pub fn load() -> Option<Theme> {
    Theme::parse(&std::fs::read_to_string(path()?).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palettes_are_legible() {
        for t in [Theme::fallback(true), Theme::fallback(false)] {
            for c in [t.ink, t.muted, t.accent] {
                assert!(contrast(c, t.bg) >= 4.5);
            }
            assert!(contrast(t.selected, t.selection) >= 4.5);
        }
        assert!(Theme::parse("background = bad").is_none());
    }
}
