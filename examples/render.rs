//! Native GDI render previews, outside the game. Does not write player progress.
//! Usage: render <output folder> [theme file]; without a theme file, the built-in theme is used.
fn main() {
    use achievements::{draw, settings::Preferences, theme::Theme};
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    let theme = match std::env::args().nth(2) {
        Some(path) => {
            let text = achievements::theme_store::read(path.as_ref()).expect("readable theme file");
            let parsed = Theme::parse(&text);
            for w in &parsed.warnings {
                eprintln!("{path}: {w}");
            }
            parsed.theme
        }
        None => Theme::builtin(),
    };
    std::fs::create_dir_all(&out).unwrap();
    achievements::locale::set(achievements::locale::Locale::Pt);
    let p = achievements::state::Progress::from_text("1 100 5\n2 100 5\n13 18 0\n15 33 0\n49 100 6\n");
    let icons = achievements::icons::load_all(&out.join("icons"));
    let prefs = Preferences::default();
    std::fs::write(out.join("toast.bmp"), draw::toast(0, icons[0].as_ref(), 1.0, &theme).expect("GDI canvas unavailable").to_bmp()).unwrap();
    for page in 0..draw::pages() {
        std::fs::write(out.join(format!("list{}.bmp",page+1)), draw::list_with_hint(&p, &icons, page, 1.0, 1080, false, &prefs, &theme).expect("GDI canvas unavailable").to_bmp()).unwrap();
    }
    // Settings: the root page and each category, with the second row selected.
    let rows = draw::ThemeRow { name: &theme.name, file: None, folder_error: false };
    for page in 0..=4 {
        let c = draw::preferences(&prefs, page, 1, 1.0, 1080, true, None, None, false, 0, false, false, &theme, &rows);
        std::fs::write(out.join(format!("settings{page}.bmp")), c.expect("GDI canvas unavailable").to_bmp()).unwrap();
    }
}
