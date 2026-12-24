use rune::Icon;

macro_rules! stroke {
    ($id:ident,$path:literal) => {
        pub static $id:Icon=Icon{name:concat!("verse-",stringify!($id)),view:24.,body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" d=""#,$path,r#""/>"#)};
    };
}
stroke!(
    BOOK,
    "M12 6 Q7 3 2 5 V19 Q7 17 12 20 Q17 17 22 19 V5 Q17 3 12 6 V20"
);
stroke!(
    OPEN,
    "M3 17 V5 Q3 4 4 4 H9 L12 7 H19 Q20 7 20 8 V10 M3 19 L6 10 H22 L19 19 Z"
);
stroke!(
    PANEL,
    "M4 4 H20 Q21 4 21 5 V19 Q21 20 20 20 H4 Q3 20 3 19 V5 Q3 4 4 4 M9 4 V20"
);
stroke!(CLOSE, "M6 6 L18 18 M6 18 L18 6");
stroke!(LEFT, "M14.5 5 L7.5 12 L14.5 19");
stroke!(RIGHT, "M9.5 5 L16.5 12 L9.5 19");
stroke!(MINUS, "M5 12 H19");
stroke!(PLUS, "M5 12 H19 M12 5 V19");
stroke!(CHECK, "M4 12 L10 18 L20 6");
stroke!(
    HISTORY,
    "M4 10 A8.5 8.5 0 1 1 5 17 M4 5 V10 H9 M12 8 V13 L15 15"
);
stroke!(
    WORD,
    "M5 4 Q5 3 6 3 H18 Q19 3 19 4 V21 L12 16 L5 21 Z M9 8 H15 M12 5 V11"
);
stroke!(
    HELP,
    "M21 12 A9 9 0 1 1 3 12 A9 9 0 1 1 21 12 M9.5 9 A2.5 2.5 0 1 1 13 11.3 Q12 11.8 12 13 M12 16 V16.2"
);
pub static PLAY: Icon = Icon {
    name: "play-verse",
    view: 24.,
    body: r#"<path fill="currentColor" d="M6 4 Q6 2 8 3 L21 11 Q22.5 12 21 13 L8 21 Q6 22 6 20 Z"/>"#,
};
pub static PAUSE: Icon = Icon {
    name: "pause-verse",
    view: 24.,
    body: r#"<path fill="currentColor" d="M5 4 H10 V20 H5 Z M14 4 H19 V20 H14 Z"/>"#,
};
