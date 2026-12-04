//! Rich composer helpers: clipboard (text, images, copied files), pasted-image and long-text
//! attachments, picture thumbnails, and live Markdown styling while typing.
//!
//! The original lists "Rich text composer — Show formatted Markdown as you type", "Attached
//! image(s)", "Pasted text is too large for this message" and "Attach dropped files"
//! (SettingsPanels-*.js, _chat-*.js).

use crate::theme::{self, Palette};
use eframe::egui::{self, text::LayoutJob, ColorImage, FontId, TextFormat, TextureHandle};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Pasted text longer than this becomes an attached text file instead of filling the box
/// (estimated threshold; the original only says "too large").
pub const LONG_PASTE_CHARS: usize = 4000;
pub const LONG_PASTE_LINES: usize = 80;

pub fn attachments_dir() -> PathBuf {
    let d = crate::model::Store::data_dir().join("attachments");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn stamp() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{}-{:03}", t.as_secs(), t.subsec_millis())
}

pub fn save_image(img: &ColorImage) -> Option<String> {
    let [w, h] = img.size;
    let mut buf = Vec::with_capacity(w * h * 4);
    for px in &img.pixels {
        buf.extend_from_slice(&px.to_srgba_unmultiplied());
    }
    let path = attachments_dir().join(format!("pasted-image-{}.png", stamp()));
    image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8).ok()?;
    Some(path.to_string_lossy().to_string())
}

pub fn save_text(text: &str) -> Option<String> {
    let path = attachments_dir().join(format!("pasted-text-{}.txt", stamp()));
    std::fs::write(&path, text).ok()?;
    Some(path.to_string_lossy().to_string())
}

pub fn is_image(path: &str) -> bool {
    let l = path.to_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"].iter().any(|e| l.ends_with(e))
}

pub fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// What a Ctrl+V found on the clipboard.
pub enum Clip {
    Text(String),
    Image(Arc<ColorImage>),
    Files(Vec<String>),
    Nothing,
}

pub fn read_clipboard() -> Clip {
    let Ok(mut cb) = arboard::Clipboard::new() else { return Clip::Nothing };
    if let Ok(t) = cb.get_text() {
        let t = t.replace("\r\n", "\n");
        if !t.is_empty() {
            return Clip::Text(t);
        }
    }
    if let Ok(files) = cb.get().file_list() {
        if !files.is_empty() {
            return Clip::Files(files.into_iter().map(|p| p.to_string_lossy().to_string()).collect());
        }
    }
    if let Ok(img) = cb.get_image() {
        let ci = ColorImage::from_rgba_unmultiplied([img.width, img.height], &img.bytes);
        return Clip::Image(Arc::new(ci));
    }
    Clip::Nothing
}

/// Keys the composer handles itself so lists behave like a notes app.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditKey {
    Newline,
    Tab,
    ShiftTab,
}

fn byte_at(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(s.len())
}

/// The list marker at the start of `rest` ("- ", "* ", "• ", "3. "), if any.
fn list_marker(rest: &str) -> Option<String> {
    for m in ["- ", "* ", "• "] {
        if rest.starts_with(m) {
            return Some(m.to_string());
        }
    }
    let d = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    if d > 0 && rest[d..].starts_with(". ") {
        return Some(rest[..d + 2].to_string());
    }
    None
}

fn next_marker(m: &str) -> String {
    let d: String = m.chars().take_while(|c| c.is_ascii_digit()).collect();
    match d.parse::<u64>() {
        Ok(n) => format!("{}. ", n + 1),
        Err(_) => m.to_string(),
    }
}

/// Applies a newline / Tab / Shift+Tab with list rules to `text`, where the selection is
/// `[start, end)` in characters. Returns the new cursor (in characters), or None when the key
/// isn't handled here (Tab outside a list).
///
/// * New line on a list item continues the list ("- ", or the next number); on an empty
///   item it ends the list.
/// * "-" (or "*") followed by Tab turns the line into a list item; Tab on a list item
///   indents it two spaces, Shift+Tab takes them back.
pub fn apply_edit(text: &mut String, start: usize, end: usize, key: EditKey) -> Option<usize> {
    let (start, end) = (start.min(end), start.max(end));
    let sb = byte_at(text, start);
    let eb = byte_at(text, end);
    let line_start = text[..sb].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = text[sb..].find('\n').map(|i| sb + i).unwrap_or(text.len());
    let line = text[line_start..line_end].to_string();
    let indent_len = line.len() - line.trim_start_matches(' ').len();
    let indent = line[..indent_len].to_string();
    let rest = &line[indent_len..];
    let marker = list_marker(rest);
    let chars_before_line = text[..line_start].chars().count();
    match key {
        EditKey::Newline => {
            if let Some(m) = &marker {
                if rest.trim_end() == m.trim_end() && start == end {
                    // Empty item: end the list.
                    text.replace_range(line_start..line_end, "");
                    return Some(chars_before_line);
                }
                let insert = format!("\n{indent}{}", next_marker(m));
                text.replace_range(sb..eb, &insert);
                return Some(start + insert.chars().count());
            }
            text.replace_range(sb..eb, "\n");
            Some(start + 1)
        }
        EditKey::Tab => {
            let trimmed = rest.trim_end();
            if marker.is_none() && (trimmed == "-" || trimmed == "*") {
                let new_line = format!("{indent}- ");
                let n = new_line.chars().count();
                text.replace_range(line_start..line_end, &new_line);
                return Some(chars_before_line + n);
            }
            if marker.is_some() {
                text.insert_str(line_start, "  ");
                return Some(end + 2);
            }
            None
        }
        EditKey::ShiftTab => {
            if marker.is_some() && indent_len >= 2 {
                text.replace_range(line_start..line_start + 2, "");
                return Some(start.saturating_sub(2).max(chars_before_line));
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(t: &str, cur: usize, k: EditKey) -> (String, Option<usize>) {
        let mut s = t.to_string();
        let c = apply_edit(&mut s, cur, cur, k);
        (s, c)
    }
    #[test]
    fn dash_tab_makes_a_list_item() {
        assert_eq!(run("-", 1, EditKey::Tab), ("- ".into(), Some(2)));
    }
    #[test]
    fn newline_continues_and_ends_lists() {
        assert_eq!(run("- a", 3, EditKey::Newline), ("- a\n- ".into(), Some(6)));
        assert_eq!(run("1. a", 4, EditKey::Newline), ("1. a\n2. ".into(), Some(8)));
        assert_eq!(run("- a\n- ", 6, EditKey::Newline), ("- a\n".into(), Some(4)));
        assert_eq!(run("hello", 5, EditKey::Newline), ("hello\n".into(), Some(6)));
    }
    #[test]
    fn tab_indents_list_items() {
        assert_eq!(run("- a", 3, EditKey::Tab), ("  - a".into(), Some(5)));
        assert_eq!(run("  - a", 5, EditKey::ShiftTab), ("- a".into(), Some(3)));
        assert_eq!(run("plain", 5, EditKey::Tab), ("plain".into(), None));
    }
}

/// Small textures for pictures shown in the composer and the timeline.
#[derive(Default)]
pub struct Thumbs {
    cache: HashMap<String, Option<TextureHandle>>,
}

impl Thumbs {
    pub fn get(&mut self, ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
        if let Some(t) = self.cache.get(path) {
            return t.clone();
        }
        let tex = image::open(path).ok().map(|img| {
            let img = img.thumbnail(640, 640).to_rgba8();
            let ci = ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            ctx.load_texture(path, ci, egui::TextureOptions::LINEAR)
        });
        self.cache.insert(path.to_string(), tex.clone());
        tex
    }
}

/// Live Markdown styling for the composer: **bold**, `code`, ``` fences, # headings,
/// list markers, @file mentions and /commands.
pub fn composer_job(text: &str, p: &Palette, size: f32, wrap: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let normal = TextFormat { font_id: FontId::proportional(size), color: p.text, ..Default::default() };
    let faint = TextFormat { color: p.faint, ..normal.clone() };
    let bold = TextFormat { font_id: theme::semibold(size), color: p.heading, ..Default::default() };
    let code = TextFormat { font_id: FontId::monospace(size - 1.5), color: p.text, background: p.code_bg, ..Default::default() };
    let mention = TextFormat { color: p.primary, ..normal.clone() };
    let mut in_fence = false;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    for line in lines {
        let t = line.trim_start();
        if t.starts_with("```") {
            in_fence = !in_fence;
            job.append(line, 0.0, TextFormat { color: p.faint, ..code.clone() });
            continue;
        }
        if in_fence {
            job.append(line, 0.0, code.clone());
            continue;
        }
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && t[hashes..].starts_with(' ') {
            let lead = line.len() - t.len();
            job.append(&line[..lead + hashes], 0.0, faint.clone());
            job.append(&line[lead + hashes..], 0.0, bold.clone());
            continue;
        }
        let mut rest = line;
        let numbered = {
            let d = t.chars().take_while(|c| c.is_ascii_digit()).count();
            (d > 0 && t[d..].starts_with(". ")).then(|| t[..d + 2].to_string())
        };
        let markers: Vec<String> = ["- ", "* ", "• ", "> "].iter().map(|s| s.to_string()).chain(numbered).collect();
        for m in &markers {
            if t.starts_with(m.as_str()) {
                let lead = line.len() - t.len() + m.len();
                // List markers in the accent colour, so a list reads as a list while typing.
                let style = if m == "> " { faint.clone() } else { TextFormat { font_id: theme::semibold(size), ..mention.clone() } };
                job.append(&line[..lead], 0.0, style);
                rest = &line[lead..];
                break;
            }
        }
        inline(&mut job, rest, &normal, &bold, &code, &mention, &faint);
    }
    if text.is_empty() {
        job.append("", 0.0, normal);
    }
    job
}

fn inline(job: &mut LayoutJob, s: &str, normal: &TextFormat, bold: &TextFormat, code: &TextFormat, mention: &TextFormat, faint: &TextFormat) {
    let mut i = 0;
    let b = s.as_bytes();
    let mut plain_start = 0;
    let flush = |job: &mut LayoutJob, from: usize, to: usize| {
        if to > from {
            job.append(&s[from..to], 0.0, normal.clone());
        }
    };
    while i < b.len() {
        if s[i..].starts_with("**") {
            if let Some(end) = s[i + 2..].find("**") {
                flush(job, plain_start, i);
                job.append("**", 0.0, faint.clone());
                job.append(&s[i + 2..i + 2 + end], 0.0, bold.clone());
                job.append("**", 0.0, faint.clone());
                i += end + 4;
                plain_start = i;
                continue;
            }
        }
        if b[i] == b'`' {
            if let Some(end) = s[i + 1..].find('`') {
                flush(job, plain_start, i);
                job.append(&s[i..i + end + 2], 0.0, code.clone());
                i += end + 2;
                plain_start = i;
                continue;
            }
        }
        let at_word_start = i == 0 || b[i - 1].is_ascii_whitespace();
        if at_word_start && (b[i] == b'@' || (b[i] == b'/' && i == 0) || b[i] == b'$') {
            let end = s[i..].find(char::is_whitespace).map(|e| i + e).unwrap_or(s.len());
            if end > i + 1 {
                flush(job, plain_start, i);
                job.append(&s[i..end], 0.0, mention.clone());
                i = end;
                plain_start = i;
                continue;
            }
        }
        // Step by one character, not one byte.
        i += s[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    flush(job, plain_start, s.len());
}
