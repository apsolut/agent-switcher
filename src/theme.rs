//! Colours and fonts. Light colours were measured from a picture of the original window;
//! the dark set is estimated from its zinc palette.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub sidebar_border: Color32,
    pub composer: Color32,
    pub composer_border: Color32,
    pub popover: Color32,
    pub popover_border: Color32,
    pub text: Color32,
    pub heading: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub toggle_on: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub send_idle: Color32,
    pub message: Color32,
    pub success: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub add_bg: Color32,
    pub del_bg: Color32,
    pub code_bg: Color32,
    /// Corner rounding as a share of the original's (1.0 = as designed; Instrument uses 2px).
    pub round: f32,
    /// A signal bar on the left of the selected row (Instrument's inset signal rule).
    pub accent_bar: bool,
    /// Font file name keywords to look for, in order; Segoe UI / Consolas otherwise.
    pub sans_fonts: &'static [&'static str],
    pub mono_fonts: &'static [&'static str],
    pub name: &'static str,
}

impl Palette {
    /// A corner radius scaled for this theme.
    pub fn r(&self, px: f32) -> f32 {
        (px * self.round).max(if self.round < 0.5 { 2.0_f32.min(px) } else { 0.0 })
    }
    /// The same, as egui's whole-pixel radius.
    pub fn cr(&self, px: u8) -> u8 {
        self.r(px as f32).round() as u8
    }
}

pub const LIGHT: Palette = Palette {
    dark: false,
    bg: Color32::from_rgb(0xf8, 0xf7, 0xf9),
    sidebar: Color32::from_rgb(0xec, 0xe9, 0xf3),
    sidebar_border: Color32::from_rgb(0xe1, 0xde, 0xe1),
    composer: Color32::from_rgb(0xf2, 0xf0, 0xf3),
    composer_border: Color32::from_rgb(0xe5, 0xe0, 0xf0),
    popover: Color32::from_rgb(0xf1, 0xf0, 0xf3),
    popover_border: Color32::from_rgb(0xe3, 0xe1, 0xe6),
    text: Color32::from_rgb(0x2d, 0x24, 0x30),
    heading: Color32::from_rgb(0x2d, 0x1e, 0x2c),
    muted: Color32::from_rgb(0x71, 0x66, 0x72),
    faint: Color32::from_rgb(0x9a, 0x92, 0x9c),
    hover: Color32::from_rgb(0xe4, 0xe1, 0xec),
    selected: Color32::from_rgb(0xdf, 0xdb, 0xe8),
    toggle_on: Color32::from_rgb(0xe5, 0xe0, 0xf0),
    primary: Color32::from_rgb(0x2f, 0x4f, 0xd6),
    on_primary: Color32::WHITE,
    send_idle: Color32::from_rgb(0xcb, 0xc9, 0xcb),
    message: Color32::from_rgb(0xe8, 0xe6, 0xea),
    success: Color32::from_rgb(0x10, 0xb9, 0x81),
    error: Color32::from_rgb(0xef, 0x44, 0x44),
    warning: Color32::from_rgb(0xf5, 0x9e, 0x0b),
    add_bg: Color32::from_rgb(0xdc, 0xf5, 0xe6),
    del_bg: Color32::from_rgb(0xfb, 0xe1, 0xe1),
    code_bg: Color32::from_rgb(0xee, 0xec, 0xf1),
    round: 1.0,
    accent_bar: false,
    sans_fonts: &[],
    mono_fonts: &[],
    name: "Light",
};

pub const DARK: Palette = Palette {
    dark: true,
    bg: Color32::from_rgb(0x16, 0x15, 0x18),
    sidebar: Color32::from_rgb(0x1d, 0x1b, 0x21),
    sidebar_border: Color32::from_rgb(0x2c, 0x2a, 0x30),
    composer: Color32::from_rgb(0x22, 0x20, 0x26),
    composer_border: Color32::from_rgb(0x33, 0x30, 0x3a),
    popover: Color32::from_rgb(0x24, 0x22, 0x28),
    popover_border: Color32::from_rgb(0x36, 0x33, 0x3c),
    text: Color32::from_rgb(0xe6, 0xe3, 0xea),
    heading: Color32::from_rgb(0xf4, 0xf2, 0xf7),
    muted: Color32::from_rgb(0x9d, 0x96, 0xa3),
    faint: Color32::from_rgb(0x6f, 0x69, 0x76),
    hover: Color32::from_rgb(0x2b, 0x28, 0x31),
    selected: Color32::from_rgb(0x32, 0x2f, 0x39),
    toggle_on: Color32::from_rgb(0x34, 0x30, 0x3e),
    primary: Color32::from_rgb(0x5b, 0x74, 0xf0),
    on_primary: Color32::WHITE,
    send_idle: Color32::from_rgb(0x4a, 0x46, 0x50),
    message: Color32::from_rgb(0x2a, 0x27, 0x2f),
    success: Color32::from_rgb(0x34, 0xd3, 0x99),
    error: Color32::from_rgb(0xf8, 0x71, 0x71),
    warning: Color32::from_rgb(0xfb, 0xbf, 0x24),
    add_bg: Color32::from_rgb(0x15, 0x3a, 0x2a),
    del_bg: Color32::from_rgb(0x45, 0x1c, 0x1f),
    code_bg: Color32::from_rgb(0x1f, 0x1d, 0x23),
    round: 1.0,
    accent_bar: false,
    sans_fonts: &[],
    mono_fonts: &[],
    name: "Dark",
};

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

// ---- Themes from apsolut-skills/design (values and where each one came from) ----
//
// Ghibli (ghibli-design/theme.css + reference.md): cornflower blue + slate, teal / coral /
// gold accents, blue-tinted page wash with white cards, Figtree, 12px radius, one border token.
pub const GHIBLI: Palette = Palette {
    dark: false,
    bg: hex(0xf0f5f9),              // --background (page wash; "never a white page")
    sidebar: hex(0xf8fafc),         // --sidebar
    sidebar_border: hex(0xe2e8f0),  // --border (the one border token)
    composer: hex(0xffffff),        // --card
    composer_border: hex(0xd4e4f2), // brand-tinted border (reference.md §3)
    popover: hex(0xffffff),         // --popover
    popover_border: hex(0xe2e8f0),  // --border
    text: hex(0x1e293b),            // --foreground (max text darkness)
    heading: hex(0x1e293b),         // --foreground
    muted: hex(0x64748b),           // --muted-foreground
    faint: hex(0x94a3b8),           // muted text (reference.md §1)
    hover: hex(0xf1f5f9),           // --muted
    selected: hex(0xe8f0f8),        // --accent / --brand-light
    toggle_on: hex(0xd4e4f2),       // tabs list background (reference.md §4)
    primary: hex(0x3a6ea5),         // --primary / --brand
    on_primary: hex(0xffffff),      // --primary-foreground
    send_idle: hex(0xcbd5e1),       // slate-300 (estimated: idle state isn't specified)
    message: hex(0xe8f0f8),         // --secondary
    success: hex(0x7bb3a8),         // --teal (teal = success)
    error: hex(0xef4444),           // --destructive (raw red only for destructive)
    warning: hex(0xc5922c),         // darkened gold for text on white (reference.md §4)
    add_bg: hex(0xe6f3f1),          // --teal-light
    del_bg: hex(0xfdf0eb),          // --coral-light
    code_bg: hex(0xf1f5f9),         // --muted
    round: 1.0,                     // 12px base radius ≈ the original's rounding
    accent_bar: false,
    sans_fonts: &["figtree"],
    mono_fonts: &[],
    name: "Ghibli",
};

// Instrument "Paper" (apsolut-instrument-sites/references/design-system.md §1, Swiss
// Vermilion preset, Triad A fonts): mineral paper, 1px drafting rules, one signal accent,
// 2px corners.
pub const PAPER: Palette = Palette {
    dark: false,
    bg: hex(0xf5f4ef),              // --paper
    sidebar: hex(0xeceae2),         // --stone (rail backgrounds)
    sidebar_border: hex(0xdcd9ce),  // --rule
    composer: hex(0xffffff),        // --surface
    composer_border: hex(0xbdb9ac), // --rule-strong (input frames)
    popover: hex(0xffffff),         // --surface
    popover_border: hex(0xbdb9ac),  // --rule-strong
    text: hex(0x2e2d2a),            // --body
    heading: hex(0x111110),         // --ink
    muted: hex(0x68665f),           // --muted
    faint: hex(0x8f8c83),           // between --muted and --rule-strong (estimated)
    hover: hex(0xeceae2),           // --stone
    selected: hex(0xe4e1d7),        // a step below --stone (estimated)
    toggle_on: hex(0xf2e1da),       // --signal-soft over --paper
    primary: hex(0xd9381e),         // --signal (Swiss Vermilion)
    on_primary: hex(0xffffff),      // white on #D9381E = 4.64:1
    send_idle: hex(0xbdb9ac),       // --rule-strong
    message: hex(0xeceae2),         // --stone
    success: hex(0x127848),         // --ok
    error: hex(0xd9381e),           // --signal (alert detent)
    warning: hex(0x8f5607),         // amber ink for text on paper (§4.3)
    add_bg: hex(0xe1ebe1),          // --ok at 10% over --paper
    del_bg: hex(0xf2e1da),          // --signal-soft over --paper
    code_bg: hex(0xeceae2),         // --stone
    round: 0.17,                    // border-radius: 2px everywhere (tokens-and-shell.css)
    accent_bar: true,
    sans_fonts: &["plusjakartasans", "plus jakarta", "jakarta"],
    mono_fonts: &["geistmono", "geist mono"],
    name: "Paper",
};

// Instrument "Carbon" (same source, html[data-theme="dark"] column): bright signal with dark
// text on fills (white on #FF5233 fails AA).
pub const CARBON: Palette = Palette {
    dark: true,
    bg: hex(0x0e0e0d),              // --paper (Carbon)
    sidebar: hex(0x151513),         // --stone
    sidebar_border: hex(0x262622),  // --rule
    composer: hex(0x191917),        // --surface
    composer_border: hex(0x3a3a34), // --rule-strong
    popover: hex(0x191917),         // --surface
    popover_border: hex(0x3a3a34),  // --rule-strong
    text: hex(0xcac7bc),            // --body
    heading: hex(0xf3f1ea),         // --ink
    muted: hex(0x949186),           // --muted
    faint: hex(0x6b6960),           // between --muted and --rule-strong (estimated)
    hover: hex(0x1d1d1a),           // between --stone and --surface (estimated)
    selected: hex(0x262622),        // --rule
    toggle_on: hex(0x321813),       // --signal-soft over --paper
    primary: hex(0xff5233),         // --signal (Carbon)
    on_primary: hex(0x0e0e0d),      // dark text on bright signal = 6.72:1 (§4.1)
    send_idle: hex(0x3a3a34),       // --rule-strong
    message: hex(0x191917),         // --surface
    success: hex(0x28b87a),         // --ok
    error: hex(0xff5233),           // --signal
    warning: hex(0xf2b249),         // brightened amber ink (§4.3)
    add_bg: hex(0x11221a),          // --ok at 12% over --paper
    del_bg: hex(0x2b1612),          // --signal at 12% over --paper
    code_bg: hex(0x121210),         // --night
    round: 0.17,
    accent_bar: true,
    sans_fonts: &["plusjakartasans", "plus jakarta", "jakarta"],
    mono_fonts: &["geistmono", "geist mono"],
    name: "Carbon",
};

/// Font files installed on this computer (system and this user's fonts folder).
fn font_files() -> Vec<std::path::PathBuf> {
    let mut dirs = vec![std::path::PathBuf::from("C:\\Windows\\Fonts")];
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(std::path::PathBuf::from(l).join("Microsoft").join("Windows").join("Fonts"));
    }
    let mut out = Vec::new();
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                if ext == "ttf" || ext == "otf" {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// The regular (or variable) and semibold files of an installed family, by file-name keyword.
fn find_family(files: &[std::path::PathBuf], keywords: &[&str]) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)> {
    for kw in keywords {
        let kw = kw.replace(' ', "").to_lowercase();
        let matches: Vec<&std::path::PathBuf> = files
            .iter()
            .filter(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase().replace([' ', '-', '_'], "").contains(&kw)).unwrap_or(false))
            .collect();
        if matches.is_empty() {
            continue;
        }
        let name = |p: &std::path::PathBuf| p.file_name().unwrap().to_string_lossy().to_lowercase();
        let regular = matches
            .iter()
            .find(|p| name(p).contains("regular"))
            .or_else(|| matches.iter().find(|p| (name(p).contains("wght") || name(p).contains("variable")) && !name(p).contains("italic")))
            .or_else(|| matches.iter().find(|p| !name(p).contains("italic")))
            .map(|p| (*p).clone())?;
        let semibold = matches.iter().find(|p| name(p).contains("semibold") && !name(p).contains("italic")).map(|p| (*p).clone());
        return Some((regular, semibold));
    }
    None
}

/// Loads the fonts for a theme: its own families when installed (Figtree for Ghibli, Plus
/// Jakarta Sans + Geist Mono for Paper and Carbon), Segoe UI and Consolas otherwise. Nothing is
/// downloaded.
/// Whether a font matching this file-name keyword is installed.
pub fn font_installed(keyword: &str) -> bool {
    !keyword.trim().is_empty() && find_family(&font_files(), &[keyword.trim()]).is_some()
}

/// The font family the terminal draws with ("term": the chosen terminal font, else mono).
pub fn term_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("term".into()))
}

pub fn install_fonts(ctx: &egui::Context, p: &Palette, terminal_font: &str) {
    let mut fonts = FontDefinitions::default();
    let want_term = !terminal_font.trim().is_empty();
    let files = if p.sans_fonts.is_empty() && p.mono_fonts.is_empty() && !want_term { Vec::new() } else { font_files() };
    let term = if want_term { find_family(&files, &[terminal_font.trim()]) } else { None };
    let sans = find_family(&files, p.sans_fonts);
    let mono = find_family(&files, p.mono_fonts);
    let s = |x: &std::path::PathBuf| x.to_string_lossy().to_string();
    // The original uses Inter; Segoe UI is the closest font every Windows has.
    let candidates: Vec<(&str, String, FontFamily)> = vec![
        ("ui", sans.as_ref().map(|(r, _)| s(r)).unwrap_or_else(|| "C:\\Windows\\Fonts\\segoeui.ttf".into()), FontFamily::Proportional),
        (
            "ui-semibold",
            match &sans {
                Some((r, sb)) => s(sb.as_ref().unwrap_or(r)),
                None => "C:\\Windows\\Fonts\\seguisb.ttf".into(),
            },
            FontFamily::Name("semibold".into()),
        ),
        ("mono", mono.as_ref().map(|(r, _)| s(r)).unwrap_or_else(|| "C:\\Windows\\Fonts\\consola.ttf".into()), FontFamily::Monospace),
        ("symbols", "C:\\Windows\\Fonts\\seguisym.ttf".into(), FontFamily::Proportional),
    ];
    let mut have_semibold = false;
    for (name, path, family) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            let list = fonts.families.entry(family.clone()).or_default();
            if name == "symbols" {
                list.push(name.to_string());
            } else {
                list.insert(0, name.to_string());
            }
            if name == "ui-semibold" {
                have_semibold = true;
            }
        }
    }
    let prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let semi = fonts.families.entry(FontFamily::Name("semibold".into())).or_default();
    if !have_semibold {
        semi.clear();
    }
    for f in prop {
        if !semi.contains(&f) {
            semi.push(f);
        }
    }
    // The terminal: the chosen (e.g. Nerd) font first, then the monospace list, then symbols.
    let mut term_list: Vec<String> = Vec::new();
    if let Some((r, _)) = &term {
        if let Ok(bytes) = std::fs::read(r) {
            fonts.font_data.insert("term".into(), Arc::new(FontData::from_owned(bytes)));
            term_list.push("term".into());
        }
    }
    for f in fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default() {
        if !term_list.contains(&f) {
            term_list.push(f);
        }
    }
    if fonts.font_data.contains_key("symbols") {
        term_list.push("symbols".into());
    }
    fonts.families.insert(FontFamily::Name("term".into()), term_list);
    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::find_family;
    use std::path::PathBuf;
    fn p(v: &[&str]) -> Vec<PathBuf> {
        v.iter().map(|s| PathBuf::from(format!("C:\\Fonts\\{s}"))).collect()
    }
    #[test]
    fn picks_regular_and_semibold_from_static_files() {
        let files = p(&["Figtree-Italic.ttf", "Figtree-SemiBold.ttf", "Figtree-Regular.ttf", "segoeui.ttf"]);
        let (r, sb) = find_family(&files, &["figtree"]).unwrap();
        assert!(r.ends_with("Figtree-Regular.ttf"));
        assert!(sb.unwrap().ends_with("Figtree-SemiBold.ttf"));
    }
    #[test]
    fn skips_the_italic_variable_file() {
        let files = p(&["PlusJakartaSans-Italic[wght].ttf", "PlusJakartaSans[wght].ttf"]);
        let (r, _) = find_family(&files, &["plusjakartasans"]).unwrap();
        assert!(r.ends_with("PlusJakartaSans[wght].ttf"));
    }
    #[test]
    fn nothing_installed_means_fallback() {
        assert!(find_family(&p(&["segoeui.ttf", "consola.ttf"]), &["figtree"]).is_none());
    }
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.popover;
    v.window_stroke = egui::Stroke::new(1.0, p.popover_border);
    v.extreme_bg_color = p.composer;
    v.faint_bg_color = p.composer;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.primary;
    v.selection.bg_fill = p.primary.gamma_multiply(0.25);
    v.selection.stroke = egui::Stroke::new(1.0, p.primary);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.sidebar_border);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = p.composer;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.active.weak_bg_fill = p.selected;
    v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
    v.widgets.active.bg_stroke = egui::Stroke::NONE;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.corner_radius = egui::CornerRadius::same(p.cr(7));
    }
    v.window_corner_radius = egui::CornerRadius::same(p.cr(12));
    v.menu_corner_radius = egui::CornerRadius::same(p.cr(10));
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Heading, semibold(20.0));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.0));
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
        s.spacing.interact_size.y = 26.0;
    });
}
