//! A real terminal: a shell in a pseudo-console (ConPTY on Windows) whose output is parsed by
//! a VT100 emulator and drawn as a grid of coloured cells. Interactive programs, colours,
//! cursor movement and scrollback work; keys are sent as terminal escape sequences.

use eframe::egui::{self, pos2, vec2, Color32, FontId, Key, Rect, Sense, Stroke};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct Term {
    pub title: String,
    pub cwd: String,
    pub shell: String,
    parser: Arc<Mutex<vt100::Parser>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    pub exited: Arc<AtomicBool>,
    pub bytes_read: Arc<std::sync::atomic::AtomicUsize>,
    rows: u16,
    cols: u16,
    scroll: usize,
}

fn nz(v: u16) -> NonZeroU16 {
    NonZeroU16::new(v.max(1)).unwrap()
}

/// The shell program and its arguments for a setting ("pwsh", "powershell", "cmd", "bash").
fn shell_command(shell: &str) -> CommandBuilder {
    match shell {
        "cmd" => CommandBuilder::new("cmd.exe"),
        "bash" => {
            let bash = crate::tools::git_bash().unwrap_or_else(|| "bash.exe".into());
            let mut c = CommandBuilder::new(bash);
            c.args(["--login", "-i"]);
            c
        }
        "powershell" => {
            let mut c = CommandBuilder::new("powershell.exe");
            c.arg("-NoLogo");
            c
        }
        other => {
            let mut c = CommandBuilder::new(if other == "pwsh" { "pwsh.exe" } else { other });
            c.arg("-NoLogo");
            c
        }
    }
}

impl Term {
    pub fn spawn(shell: &str, cwd: &str, title: String, repaint: impl Fn() + Send + Sync + 'static) -> Result<Term, String> {
        let (rows, cols) = (24u16, 100u16);
        let pty = native_pty_system();
        let pair = pty
            .openpty(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| format!("Could not open a terminal: {e}"))?;
        let mut cmd = shell_command(shell);
        if std::path::Path::new(cwd).is_dir() {
            cmd.cwd(cwd);
        }
        cmd.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(cmd).map_err(|e| format!("Could not start {shell}: {e}"))?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = Arc::new(Mutex::new(pair.master.take_writer().map_err(|e| e.to_string())?));
        let parser = Arc::new(Mutex::new(vt100::Parser::new(nz(rows), nz(cols), 5000)));
        let exited = Arc::new(AtomicBool::new(false));
        let bytes_read = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        {
            let parser = parser.clone();
            let exited = exited.clone();
            let br = bytes_read.clone();
            let w = writer.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 8192];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            br.fetch_add(n, Ordering::SeqCst);
                            if let Some(dump) = std::env::var_os("AGENTDESK_TERM_DUMP") {
                                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dump) {
                                    let _ = f.write_all(&buf[..n]);
                                }
                            }
                            let mut p = parser.lock().unwrap();
                            p.process(&buf[..n]);
                            // ConPTY asks where the cursor is (ESC[6n) and waits for the answer
                            // before it prints anything; a terminal must reply ESC[row;colR.
                            if buf[..n].windows(4).any(|s| s == b"\x1b[6n") {
                                let (r, c) = p.screen().cursor_position();
                                let reply = format!("\x1b[{};{}R", r + 1, c + 1);
                                let mut w = w.lock().unwrap();
                                let _ = w.write_all(reply.as_bytes());
                                let _ = w.flush();
                            }
                            drop(p);
                            repaint();
                        }
                    }
                }
                exited.store(true, Ordering::SeqCst);
                repaint();
            });
        }
        Ok(Term {
            title,
            cwd: cwd.to_string(),
            shell: shell.to_string(),
            parser,
            writer,
            master: pair.master,
            child,
            exited,
            bytes_read,
            rows,
            cols,
            scroll: 0,
        })
    }

    pub fn write(&mut self, bytes: &[u8]) {
        self.scroll = 0;
        let mut w = self.writer.lock().unwrap();
        let _ = w.write_all(bytes);
        let _ = w.flush();
    }

    /// Types a command and presses Enter.
    pub fn run_line(&mut self, line: &str) {
        self.write(line.as_bytes());
        self.write(b"\r");
    }

    /// The foreground colour of the first letter of each non-empty row (for checks).
    pub fn debug_colors(&self) -> String {
        let p = self.parser.lock().unwrap();
        let s = p.screen();
        let (rows, cols) = s.size();
        let mut out = Vec::new();
        for r in 0..rows.get() {
            for c in 0..cols.get() {
                if let Some(cell) = s.cell(r, c) {
                    if !cell.contents().trim().is_empty() {
                        out.push(format!("{r}:{:?}", cell.fgcolor()));
                        break;
                    }
                }
            }
        }
        out.join(" ")
    }

    /// The visible screen as plain text (for checks).
    pub fn screen_text(&self) -> String {
        self.parser.lock().unwrap().screen().contents()
    }

    pub fn kill(&mut self) {
        if let Some(pid) = self.child.process_id() {
            crate::agent::kill_tree(pid);
        }
        let _ = self.child.kill();
    }

    fn resize(&mut self, rows: u16, cols: u16) {
        if rows == self.rows && cols == self.cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        let _ = self.master.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 });
        self.parser.lock().unwrap().set_size(nz(rows), nz(cols));
    }

    /// Draws the terminal into `rect` and handles its keys while it has focus.
    pub fn ui(&mut self, ui: &mut egui::Ui, rect: Rect, id: egui::Id, pal: &crate::theme::Palette) {
        let font = crate::theme::term_font(13.0);
        let cell = ui.painter().layout_no_wrap("M".into(), font.clone(), Color32::WHITE).size();
        let (cw, ch) = (cell.x.max(5.0), (cell.y * 1.12).max(10.0));
        let cols = ((rect.width() - 12.0) / cw).floor().max(10.0) as u16;
        let rows = ((rect.height() - 8.0) / ch).floor().max(3.0) as u16;
        self.resize(rows, cols);

        let resp = ui.interact(rect, id, Sense::click());
        if resp.clicked() {
            resp.request_focus();
        }
        let focused = resp.has_focus();
        if focused {
            // Keep Tab, arrows and Escape for the shell instead of moving focus.
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true },
                )
            });
            self.handle_input(ui);
        }
        if resp.hovered() {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                let lines = (dy / ch).round() as i64;
                let max = 5000i64;
                self.scroll = (self.scroll as i64 + lines).clamp(0, max) as usize;
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }

        let bg = if pal.dark { Color32::from_rgb(0x12, 0x11, 0x14) } else { Color32::from_rgb(0x1e, 0x1d, 0x22) };
        let fg_default = Color32::from_rgb(0xe6, 0xe3, 0xea);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6.0, bg);
        if focused {
            painter.rect_stroke(rect, 6.0, Stroke::new(1.0, pal.primary.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        }
        let mut parser = self.parser.lock().unwrap();
        parser.screen_mut().set_scrollback(self.scroll);
        self.scroll = parser.screen().scrollback();
        let screen = parser.screen();
        let origin = rect.min + vec2(6.0, 4.0);
        for r in 0..rows {
            let y = origin.y + r as f32 * ch;
            let mut col = 0u16;
            while col < cols {
                let Some(c) = screen.cell(r, col) else { break };
                if c.is_wide_continuation() {
                    col += 1;
                    continue;
                }
                let (mut fg, mut bgc) = (color(c.fgcolor(), fg_default, true), color(c.bgcolor(), bg, false));
                if c.inverse() {
                    std::mem::swap(&mut fg, &mut bgc);
                }
                let x = origin.x + col as f32 * cw;
                let w = if c.is_wide() { cw * 2.0 } else { cw };
                if bgc != bg {
                    painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, ch)), 0.0, bgc);
                }
                let s = c.contents();
                if !s.is_empty() && s != " " {
                    let fg = if c.bold() { brighten(fg) } else { fg };
                    painter.text(pos2(x, y + (ch - cell.y) / 2.0), egui::Align2::LEFT_TOP, s, font.clone(), fg);
                    if c.underline() {
                        painter.line_segment([pos2(x, y + ch - 2.0), pos2(x + w, y + ch - 2.0)], Stroke::new(1.0, fg));
                    }
                }
                col += if c.is_wide() { 2 } else { 1 };
            }
        }
        if self.scroll == 0 && !screen.hide_cursor() {
            let (cr, cc) = screen.cursor_position();
            let cur = Rect::from_min_size(pos2(origin.x + cc as f32 * cw, origin.y + cr as f32 * ch), vec2(cw, ch));
            if focused {
                painter.rect_filled(cur, 1.0, fg_default.gamma_multiply(0.75));
            } else {
                painter.rect_stroke(cur, 1.0, Stroke::new(1.0, fg_default.gamma_multiply(0.6)), egui::StrokeKind::Inside);
            }
        }
        if self.scroll > 0 {
            painter.text(rect.right_top() + vec2(-10.0, 6.0), egui::Align2::RIGHT_TOP, format!("↑ {} lines", self.scroll), FontId::proportional(11.0), Color32::from_gray(160));
        }
        if self.exited.load(Ordering::SeqCst) {
            painter.text(rect.center_bottom() + vec2(0.0, -14.0), egui::Align2::CENTER_CENTER, "The shell has ended. Close this tab or open a new one.", FontId::proportional(12.0), Color32::from_gray(170));
        }
    }

    fn handle_input(&mut self, ui: &mut egui::Ui) {
        let app_cursor = self.parser.lock().unwrap().screen().application_cursor();
        let bracketed = self.parser.lock().unwrap().screen().bracketed_paste();
        let events = ui.input(|i| i.events.clone());
        let mut out: Vec<u8> = Vec::new();
        for ev in events {
            match ev {
                egui::Event::Text(t) => out.extend_from_slice(t.as_bytes()),
                egui::Event::Paste(t) => {
                    let t = t.replace("\r\n", "\n").replace('\n', "\r");
                    if bracketed {
                        out.extend_from_slice(b"\x1b[200~");
                        out.extend_from_slice(t.as_bytes());
                        out.extend_from_slice(b"\x1b[201~");
                    } else {
                        out.extend_from_slice(t.as_bytes());
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } => {
                    if modifiers.ctrl && !modifiers.alt {
                        // Ctrl+letter -> control character (Ctrl+C interrupts, Ctrl+D ends...).
                        let name = key.name();
                        if name.len() == 1 {
                            let ch = name.chars().next().unwrap().to_ascii_lowercase();
                            if ch.is_ascii_lowercase() && !(ch == 'v' && !modifiers.shift) {
                                out.push(ch as u8 - b'a' + 1);
                                continue;
                            }
                        }
                    }
                    let arrow = |c: char| if app_cursor { format!("\x1bO{c}") } else { format!("\x1b[{c}") };
                    let seq: Option<String> = match key {
                        Key::Enter => Some("\r".into()),
                        Key::Backspace => Some("\x7f".into()),
                        Key::Tab => Some(if modifiers.shift { "\x1b[Z".into() } else { "\t".into() }),
                        Key::Escape => Some("\x1b".into()),
                        Key::ArrowUp => Some(arrow('A')),
                        Key::ArrowDown => Some(arrow('B')),
                        Key::ArrowRight => Some(arrow('C')),
                        Key::ArrowLeft => Some(arrow('D')),
                        Key::Home => Some("\x1b[H".into()),
                        Key::End => Some("\x1b[F".into()),
                        Key::Delete => Some("\x1b[3~".into()),
                        Key::Insert => Some("\x1b[2~".into()),
                        Key::PageUp => Some("\x1b[5~".into()),
                        Key::PageDown => Some("\x1b[6~".into()),
                        Key::F1 => Some("\x1bOP".into()),
                        Key::F2 => Some("\x1bOQ".into()),
                        Key::F3 => Some("\x1bOR".into()),
                        Key::F4 => Some("\x1bOS".into()),
                        Key::F5 => Some("\x1b[15~".into()),
                        _ => None,
                    };
                    if let Some(s) = seq {
                        out.extend_from_slice(s.as_bytes());
                    }
                }
                _ => {}
            }
        }
        if !out.is_empty() {
            self.write(&out);
        }
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        self.kill();
    }
}

fn brighten(c: Color32) -> Color32 {
    Color32::from_rgb(c.r().saturating_add(30), c.g().saturating_add(30), c.b().saturating_add(30))
}

/// The standard 16 colours (xterm defaults), the 6×6×6 cube and the grey ramp.
fn color(c: vt100::Color, default: Color32, _fg: bool) -> Color32 {
    const BASE: [(u8, u8, u8); 16] = [
        (0x1e, 0x1d, 0x22), (0xe0, 0x5a, 0x5a), (0x5a, 0xc8, 0x7a), (0xe0, 0xb8, 0x4a),
        (0x5a, 0x8c, 0xf0), (0xc0, 0x6a, 0xe0), (0x4a, 0xc0, 0xd0), (0xd0, 0xcc, 0xd6),
        (0x70, 0x6c, 0x78), (0xff, 0x7a, 0x7a), (0x7a, 0xe8, 0x9a), (0xff, 0xd8, 0x6a),
        (0x7a, 0xac, 0xff), (0xe0, 0x8a, 0xff), (0x6a, 0xe0, 0xf0), (0xff, 0xff, 0xff),
    ];
    match c {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        vt100::Color::Idx(i) => {
            if (i as usize) < 16 {
                let (r, g, b) = BASE[i as usize];
                Color32::from_rgb(r, g, b)
            } else if i < 232 {
                let n = i - 16;
                let v = |x: u8| if x == 0 { 0 } else { 55 + x * 40 };
                Color32::from_rgb(v(n / 36), v((n / 6) % 6), v(n % 6))
            } else {
                let g = 8 + (i - 232) * 10;
                Color32::from_gray(g)
            }
        }
    }
}
