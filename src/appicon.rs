// The app's icon, drawn in code (used by build.rs for the .exe and by the window).
// An original mark: a rounded square in the app's blue with a white prompt chevron and a
// line, like a terminal waiting for input. No external images.

/// RGBA pixels of the icon at `size`×`size`.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    let radius = s * 0.22;
    let pad = s * 0.04;
    let stroke = (s * 0.085).max(1.2);
    // Chevron ">" and an underscore.
    let segs = [
        ((0.27, 0.32), (0.47, 0.50)),
        ((0.47, 0.50), (0.27, 0.68)),
        ((0.55, 0.68), (0.75, 0.68)),
    ];
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            // Rounded square coverage (signed distance, 1 px soft edge).
            let half = s / 2.0 - pad;
            let cx = (px - s / 2.0).abs() - (half - radius);
            let cy = (py - s / 2.0).abs() - (half - radius);
            let outside = (cx.max(0.0).powi(2) + cy.max(0.0).powi(2)).sqrt() + cx.max(cy).min(0.0) - radius;
            let a_bg = (0.5 - outside).clamp(0.0, 1.0);
            if a_bg <= 0.0 {
                continue;
            }
            // Vertical gradient #3d5cf0 -> #2a3fb8.
            let t = py / s;
            let (r1, g1, b1) = (0x3d as f32, 0x5c as f32, 0xf0 as f32);
            let (r2, g2, b2) = (0x2a as f32, 0x3f as f32, 0xb8 as f32);
            let mut r = r1 + (r2 - r1) * t;
            let mut g = g1 + (g2 - g1) * t;
            let mut b = b1 + (b2 - b1) * t;
            // White strokes.
            let mut cover: f32 = 0.0;
            for ((ax, ay), (bx, by)) in segs {
                let (ax, ay, bx, by) = (ax * s, ay * s, bx * s, by * s);
                let (dx, dy) = (bx - ax, by - ay);
                let len2 = dx * dx + dy * dy;
                let h = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
                let (qx, qy) = (ax + dx * h - px, ay + dy * h - py);
                let d = (qx * qx + qy * qy).sqrt() - stroke / 2.0;
                cover = cover.max((0.5 - d).clamp(0.0, 1.0));
            }
            r += (255.0 - r) * cover;
            g += (255.0 - g) * cover;
            b += (255.0 - b) * cover;
            let i = ((y * size + x) * 4) as usize;
            out[i] = r as u8;
            out[i + 1] = g as u8;
            out[i + 2] = b as u8;
            out[i + 3] = (a_bg * 255.0) as u8;
        }
    }
    out
}
