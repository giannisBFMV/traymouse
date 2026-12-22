//! Mouse colour picker: a dark flyout above the widget, drawn like the widget itself (layered window, own pixels).
//! Saturation/brightness square, hue slider, eyedropper, R G B boxes, presets, Cancel / Save.
//! The widget previews the colour live; Esc, Cancel or clicking elsewhere puts the old one back.

use crate::{rect, wide, Canvas, Look, COLOR, FONT};
use ab_glyph::FontVec;
use std::{cell::RefCell, mem::zeroed, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

// layout in 96-dpi px, relative to the panel's top-left; the window adds MARGIN all round for the shadow
const MARGIN: f32 = 20.0;
const PW: f32 = 260.0;
const PH: f32 = 352.0;
type Rect = (f32, f32, f32, f32); // x0, y0, x1, y1
const SV: Rect = (12.0, 12.0, 248.0, 162.0);
const DROPPER: Rect = (12.0, 176.0, 40.0, 204.0);
const SWATCH: (f32, f32, f32) = (58.0, 190.0, 13.0); // centre x, y, radius
const HUE: Rect = (82.0, 184.0, 248.0, 196.0);
const FIELD_Y: (f32, f32) = (216.0, 246.0);
const FIELD_W: f32 = 72.0;
const FIELD_GAP: f32 = 10.0;
const PRESET_Y: f32 = 286.0;
const PRESET_R: f32 = 10.0;
const PRESETS: [[f32; 3]; 8] = [
    COLOR, [64.0, 200.0, 255.0], [80.0, 230.0, 150.0], [255.0, 110.0, 200.0],
    [255.0, 196.0, 60.0], [255.0, 120.0, 80.0], [240.0, 240.0, 240.0], [120.0, 120.0, 130.0],
];
const CANCEL: Rect = (12.0, 308.0, 126.0, 340.0);
const SAVE: Rect = (134.0, 308.0, 248.0, 340.0);

const BG: [f32; 3] = [32.0, 32.0, 32.0];
const BORDER: [f32; 3] = [58.0, 58.0, 58.0];
const CONTROL: [f32; 3] = [45.0, 45.0, 45.0];
const CONTROL_HOVER: [f32; 3] = [58.0, 58.0, 58.0];
const MUTED: [f32; 3] = [160.0, 160.0, 160.0];
const WHITE: [f32; 3] = [255.0; 3];

fn field(i: usize) -> Rect {
    let x = SV.0 + i as f32 * (FIELD_W + FIELD_GAP);
    (x, FIELD_Y.0, x + FIELD_W, FIELD_Y.1)
}

fn preset_center(i: usize) -> (f32, f32) {
    let (x0, x1) = (SV.0 + PRESET_R, SV.2 - PRESET_R);
    (x0 + i as f32 * (x1 - x0) / (PRESETS.len() - 1) as f32, PRESET_Y)
}

fn inside(r: Rect, x: f32, y: f32) -> bool {
    x >= r.0 && x < r.2 && y >= r.1 && y < r.3
}

// ---------- colour maths ----------

/// h 0..360, s and v 0..1 -> rgb 0..255
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let f = |n: f32| {
        let k = (n + h / 60.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [f(5.0), f(3.0), f(1.0)].map(|c| (c * 255.0).round())
}

/// rgb 0..255 -> (h, s, v); `keep_h` is used when the colour has no hue (grey), so the slider doesn't jump
pub fn rgb_to_hsv(c: [f32; 3], keep_h: f32) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|v| v / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 {
        keep_h
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

// ---------- drawing helpers (pixel coords) ----------

fn rrect_sdf(r: Rect, rad: f32, x: f32, y: f32) -> f32 {
    let (cx, cy) = ((r.0 + r.2) / 2.0, (r.1 + r.3) / 2.0);
    let (qx, qy) = ((x - cx).abs() - (r.2 - r.0) / 2.0 + rad, (y - cy).abs() - (r.3 - r.1) / 2.0 + rad);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rad
}

/// Fill the shape `sdf` < 0 inside bounding box `bb`, colour per pixel, anti-aliased by distance.
fn paint(c: &mut Canvas, bb: Rect, sdf: impl Fn(f32, f32) -> f32, col: impl Fn(f32, f32) -> [f32; 3], alpha: f32) {
    for y in bb.1.floor() as i32..bb.3.ceil() as i32 + 1 {
        for x in bb.0.floor() as i32..bb.2.ceil() as i32 + 1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let cov = (0.5 - sdf(px, py)).clamp(0.0, 1.0) * alpha;
            if cov > 0.0 {
                c.blend(x, y, col(px, py), cov);
            }
        }
    }
}

fn rrect(c: &mut Canvas, r: Rect, rad: f32, col: [f32; 3]) {
    paint(c, r, |x, y| rrect_sdf(r, rad, x, y), |_, _| col, 1.0);
}

fn circle(c: &mut Canvas, cx: f32, cy: f32, rad: f32, col: [f32; 3], alpha: f32) {
    let bb = (cx - rad - 1.0, cy - rad - 1.0, cx + rad + 1.0, cy + rad + 1.0);
    paint(c, bb, |x, y| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - rad, |_, _| col, alpha);
}

fn capsule_sdf(a: (f32, f32), b: (f32, f32), rad: f32, x: f32, y: f32) -> f32 {
    let (dx, dy, px, py) = (b.0 - a.0, b.1 - a.1, x - a.0, y - a.1);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt() - rad
}

/// Dark or white, whichever reads better on `bg`.
fn ink(bg: [f32; 3]) -> [f32; 3] {
    let l = 0.299 * bg[0] + 0.587 * bg[1] + 0.114 * bg[2];
    if l > 150.0 { [20.0, 20.0, 28.0] } else { WHITE }
}

// ---------- the picker ----------

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    None,
    Sv,
    Hue,
}

pub struct Picker {
    hwnd: HWND,
    look: Look,
    original: [f32; 3],
    h: f32,
    s: f32,
    v: f32,
    focus: Option<usize>, // R, G or B box being typed in
    typed: String,
    drag: Drag,
    picking: bool, // eyedropper: the next click takes the screen colour under the cursor
    hover: (f32, f32),
    active: bool, // has had focus; losing it after that means the user clicked elsewhere
    preview: fn([f32; 3]),
    done: Option<Option<[f32; 3]>>,
}

thread_local! {
    static PICKER: RefCell<Option<Picker>> = const { RefCell::new(None) };
}

impl Picker {
    fn new(look: Look, color: [f32; 3], preview: fn([f32; 3])) -> Picker {
        let (h, s, v) = rgb_to_hsv(color, 0.0);
        Picker {
            hwnd: null_mut(), look, original: color, h, s, v, focus: None, typed: String::new(),
            drag: Drag::None, picking: false, hover: (-1.0, -1.0), active: false, preview, done: None,
        }
    }

    fn rgb(&self) -> [f32; 3] {
        hsv_to_rgb(self.h, self.s, self.v)
    }

    fn set_rgb(&mut self, c: [f32; 3]) {
        (self.h, self.s, self.v) = rgb_to_hsv(c, self.h);
        (self.preview)(self.rgb());
    }

    fn size(&self) -> (usize, usize) {
        let k = self.look.scale;
        (((PW + 2.0 * MARGIN) * k).ceil() as usize, ((PH + 2.0 * MARGIN) * k).ceil() as usize)
    }

    /// 96-dpi panel coords -> canvas pixels
    fn px(&self, r: Rect) -> Rect {
        let k = self.look.scale;
        ((r.0 + MARGIN) * k, (r.1 + MARGIN) * k, (r.2 + MARGIN) * k, (r.3 + MARGIN) * k)
    }

    fn pt(&self, x: f32, y: f32) -> (f32, f32) {
        let k = self.look.scale;
        ((x + MARGIN) * k, (y + MARGIN) * k)
    }

    fn text_centered(&self, c: &mut Canvas, text: &str, cx: f32, cy: f32, em: f32, col: [f32; 3]) {
        let (x, y) = self.pt(cx, cy);
        self.look.draw_text(c, text, x - self.look.text_width(text, em) / 2.0, y, em, col);
    }

    pub fn render(&self) -> Canvas {
        let k = self.look.scale;
        let (w, h) = self.size();
        let mut c = Canvas { w, h, px: vec![[0.0; 4]; w * h] };
        let rgb = self.rgb();
        let hover = |r: Rect| inside(r, self.hover.0, self.hover.1);

        // shadow, then the panel with a 1px border
        let panel = self.px((0.0, 0.0, PW, PH));
        let blur = 14.0 * k;
        let shadow = (panel.0, panel.1 + 4.0 * k, panel.2, panel.3 + 4.0 * k);
        paint(&mut c, (0.0, 0.0, w as f32, h as f32), |x, y| {
            let d = rrect_sdf(shadow, 10.0 * k, x, y);
            if d < 0.0 { -1.0 } else { 0.5 - (1.0 - d / blur).max(0.0).powi(2) } // cov = falloff²
        }, |_, _| [0.0; 3], 0.45);
        rrect(&mut c, panel, 10.0 * k, BORDER);
        rrect(&mut c, (panel.0 + k, panel.1 + k, panel.2 - k, panel.3 - k), 9.0 * k, BG);

        // saturation (left -> right) / brightness (top -> bottom) square
        let sv = self.px(SV);
        paint(&mut c, sv, |x, y| rrect_sdf(sv, 6.0 * k, x, y), |x, y| {
            hsv_to_rgb(self.h, ((x - sv.0) / (sv.2 - sv.0)).clamp(0.0, 1.0), 1.0 - ((y - sv.1) / (sv.3 - sv.1)).clamp(0.0, 1.0))
        }, 1.0);
        let (hx, hy) = (sv.0 + self.s * (sv.2 - sv.0), sv.1 + (1.0 - self.v) * (sv.3 - sv.1));
        circle(&mut c, hx, hy, 9.0 * k, [0.0; 3], 0.35);
        circle(&mut c, hx, hy, 8.0 * k, WHITE, 1.0);
        circle(&mut c, hx, hy, 6.0 * k, rgb, 1.0);

        // eyedropper button: a tilted pipette
        let d = self.px(DROPPER);
        let on = self.picking || hover(DROPPER);
        rrect(&mut c, d, 6.0 * k, if on { CONTROL_HOVER } else { CONTROL });
        let (cx, cy) = ((d.0 + d.2) / 2.0, (d.1 + d.3) / 2.0);
        let icon = if self.picking { rgb } else { WHITE };
        let p = |u: f32, v: f32| (cx + u * k, cy + v * k);
        paint(&mut c, d, |x, y| {
            let tip = capsule_sdf(p(-6.0, 6.0), p(1.5, -1.5), 1.2 * k, x, y);
            let bulb = capsule_sdf(p(2.5, -2.5), p(5.5, -5.5), 2.6 * k, x, y);
            let collar = capsule_sdf(p(-0.5, -4.5), p(4.5, 0.5), 1.1 * k, x, y);
            tip.min(bulb).min(collar)
        }, |_, _| icon, 1.0);

        // current colour
        let (sx, sy) = self.pt(SWATCH.0, SWATCH.1);
        circle(&mut c, sx, sy, SWATCH.2 * k + k, BORDER, 1.0);
        circle(&mut c, sx, sy, SWATCH.2 * k, rgb, 1.0);

        // hue slider
        let hb = self.px(HUE);
        let rad = (hb.3 - hb.1) / 2.0;
        paint(&mut c, hb, |x, y| rrect_sdf(hb, rad, x, y), |x, _| {
            hsv_to_rgb(((x - hb.0 - rad) / (hb.2 - hb.0 - 2.0 * rad)).clamp(0.0, 1.0) * 360.0, 1.0, 1.0)
        }, 1.0);
        let hx = hb.0 + rad + self.h / 360.0 * (hb.2 - hb.0 - 2.0 * rad);
        let hy = (hb.1 + hb.3) / 2.0;
        circle(&mut c, hx, hy, 9.0 * k, [0.0; 3], 0.35);
        circle(&mut c, hx, hy, 8.0 * k, WHITE, 1.0);
        circle(&mut c, hx, hy, 6.0 * k, hsv_to_rgb(self.h, 1.0, 1.0), 1.0);

        // R G B boxes
        for i in 0..3 {
            let r = self.px(field(i));
            let focused = self.focus == Some(i);
            rrect(&mut c, r, 6.0 * k, if focused { crate::COLOR } else if hover(field(i)) { [85.0; 3] } else { [70.0; 3] });
            rrect(&mut c, (r.0 + k, r.1 + k, r.2 - k, r.3 - k), 5.0 * k, CONTROL);
            let f = field(i);
            let text = if focused { self.typed.clone() } else { (rgb[i] as u8).to_string() };
            let (cx, cy) = ((f.0 + f.2) / 2.0, (f.1 + f.3) / 2.0);
            self.text_centered(&mut c, &text, cx, cy, 14.0, WHITE);
            if focused {
                let (x, y) = self.pt(cx, cy);
                let x = x + self.look.text_width(&text, 14.0) / 2.0 + k;
                rrect(&mut c, (x, y - 8.0 * k, x + 1.2 * k, y + 8.0 * k), 0.0, WHITE); // caret
            }
            self.text_centered(&mut c, ["R", "G", "B"][i], cx, FIELD_Y.1 + 12.0, 11.0, MUTED);
        }

        // presets
        for (i, col) in PRESETS.iter().enumerate() {
            let (x, y) = preset_center(i);
            let (px, py) = self.pt(x, y);
            let picked = col.iter().zip(rgb).all(|(a, b)| (a - b).abs() < 1.0);
            if picked || ((self.hover.0 - x).powi(2) + (self.hover.1 - y).powi(2)).sqrt() <= PRESET_R {
                circle(&mut c, px, py, (PRESET_R + 3.0) * k, if picked { WHITE } else { [110.0; 3] }, 1.0);
                circle(&mut c, px, py, (PRESET_R + 1.5) * k, BG, 1.0);
            }
            circle(&mut c, px, py, PRESET_R * k, *col, 1.0);
        }

        // buttons
        let cancel = if hover(CANCEL) { CONTROL_HOVER } else { CONTROL };
        rrect(&mut c, self.px(CANCEL), 6.0 * k, cancel);
        self.text_centered(&mut c, "Cancel", (CANCEL.0 + CANCEL.2) / 2.0, (CANCEL.1 + CANCEL.3) / 2.0, 13.0, WHITE);
        let save = if hover(SAVE) { rgb.map(|v| v + (255.0 - v) * 0.15) } else { rgb };
        rrect(&mut c, self.px(SAVE), 6.0 * k, save);
        self.text_centered(&mut c, "Save", (SAVE.0 + SAVE.2) / 2.0, (SAVE.1 + SAVE.3) / 2.0, 13.0, ink(save));
        c
    }

    fn draw(&self) {
        let (w, h) = self.size();
        let bgra = self.render().bgra();
        unsafe {
            let screen = GetDC(null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut bmi: BITMAPINFO = zeroed();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = w as i32;
            bmi.bmiHeader.biHeight = -(h as i32);
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bmp.is_null() {
                std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
                let old = SelectObject(mem, bmp);
                let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
                let src = POINT { x: 0, y: 0 };
                let size = SIZE { cx: w as i32, cy: h as i32 };
                UpdateLayeredWindow(self.hwnd, screen, null_mut(), &size, mem, &src, 0, &blend, ULW_ALPHA);
                SelectObject(mem, old);
                DeleteObject(bmp);
            }
            DeleteDC(mem);
            ReleaseDC(null_mut(), screen);
        }
    }

    /// client pixels -> 96-dpi panel coords
    fn unit(&self, lp: LPARAM) -> (f32, f32) {
        let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
        (x / self.look.scale - MARGIN, y / self.look.scale - MARGIN)
    }

    fn drag_to(&mut self, x: f32, y: f32) {
        match self.drag {
            Drag::Sv => {
                self.s = ((x - SV.0) / (SV.2 - SV.0)).clamp(0.0, 1.0);
                self.v = 1.0 - ((y - SV.1) / (SV.3 - SV.1)).clamp(0.0, 1.0);
            }
            Drag::Hue => {
                let rad = (HUE.3 - HUE.1) / 2.0;
                self.h = ((x - HUE.0 - rad) / (HUE.2 - HUE.0 - 2.0 * rad)).clamp(0.0, 1.0) * 360.0;
            }
            Drag::None => return,
        }
        (self.preview)(self.rgb());
    }

    /// Typed value -> colour channel (blank keeps the old value).
    fn commit_field(&mut self) {
        if let Some(i) = self.focus.take() {
            if let Ok(n) = self.typed.parse::<u32>() {
                let mut c = self.rgb();
                c[i] = n.min(255) as f32;
                self.set_rgb(c);
            }
        }
    }

    fn focus_field(&mut self, i: usize) {
        self.commit_field();
        self.focus = Some(i);
        self.typed = (self.rgb()[i] as u8).to_string();
    }

    fn finish(&mut self, save: bool) {
        self.commit_field();
        let result = save.then(|| self.rgb());
        (self.preview)(result.unwrap_or(self.original));
        self.done = Some(result);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.commit_field();
        if inside(SV, x, y) {
            self.drag = Drag::Sv;
        } else if inside((HUE.0, HUE.1 - 6.0, HUE.2, HUE.3 + 6.0), x, y) {
            self.drag = Drag::Hue;
        } else if inside(DROPPER, x, y) {
            self.picking = true;
            return;
        } else if let Some(i) = (0..3).find(|&i| inside(field(i), x, y)) {
            self.focus_field(i);
            return;
        } else if let Some(i) = (0..PRESETS.len()).find(|&i| {
            let (cx, cy) = preset_center(i);
            ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() <= PRESET_R + 2.0
        }) {
            self.set_rgb(PRESETS[i]);
            return;
        } else if inside(CANCEL, x, y) {
            return self.finish(false);
        } else if inside(SAVE, x, y) {
            return self.finish(true);
        }
        self.drag_to(x, y);
    }

    fn key(&mut self, vk: u16) {
        let Some(i) = self.focus else {
            match vk {
                VK_ESCAPE if self.picking => {
                    self.picking = false;
                    (self.preview)(self.rgb()); // back from the colour under the cursor
                }
                VK_ESCAPE => self.finish(false),
                VK_RETURN => self.finish(true),
                VK_TAB => self.focus_field(0),
                _ => {}
            }
            return;
        };
        match vk {
            VK_ESCAPE => self.focus = None,
            VK_RETURN => self.finish(true),
            VK_TAB => self.focus_field((i + 1) % 3),
            VK_BACK => {
                self.typed.pop();
            }
            VK_UP | VK_DOWN => {
                let n = self.typed.parse::<i32>().unwrap_or(0) + if vk == VK_UP { 1 } else { -1 };
                self.typed = n.clamp(0, 255).to_string();
                let mut c = self.rgb();
                c[i] = n.clamp(0, 255) as f32;
                self.set_rgb(c);
            }
            _ => {}
        }
    }

    fn char(&mut self, ch: char) {
        if let (Some(i), Some(_)) = (self.focus, ch.to_digit(10)) {
            if self.typed.len() >= 3 || self.typed == "0" {
                self.typed.clear();
            }
            self.typed.push(ch);
            if let Ok(n) = self.typed.parse::<u32>() {
                let mut c = self.rgb();
                c[i] = n.min(255) as f32;
                (self.h, self.s, self.v) = rgb_to_hsv(c, self.h);
                (self.preview)(self.rgb());
            }
        }
    }
}

fn screen_color() -> [f32; 3] {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let dc = GetDC(null_mut());
        let c = GetPixel(dc, p.x, p.y);
        ReleaseDC(null_mut(), dc);
        [(c & 0xFF) as f32, (c >> 8 & 0xFF) as f32, (c >> 16 & 0xFF) as f32] // COLORREF is 0x00BBGGRR
    }
}

fn with<R>(f: impl FnOnce(&mut Picker) -> R) -> Option<R> {
    PICKER.with(|p| p.borrow_mut().as_mut().map(f))
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let redraw = match msg {
        WM_LBUTTONDOWN => with(|p| {
            if p.picking {
                p.picking = false;
                ReleaseCapture();
                p.set_rgb(screen_color());
                return;
            }
            let (x, y) = p.unit(lp);
            p.click(x, y);
            if p.drag != Drag::None || p.picking {
                SetCapture(hwnd);
            }
        }),
        WM_MOUSEMOVE => with(|p| {
            p.hover = p.unit(lp);
            if p.picking {
                SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                (p.preview)(screen_color()); // show what a click would take, on the widget itself
            } else {
                p.drag_to(p.hover.0, p.hover.1);
            }
        }),
        WM_LBUTTONUP => with(|p| {
            if !p.picking {
                p.drag = Drag::None;
                ReleaseCapture();
            }
        }),
        WM_KEYDOWN => with(|p| {
            p.key(wp as u16);
            if !p.picking {
                ReleaseCapture();
            }
        }),
        WM_CHAR => with(|p| p.char(char::from_u32(wp as u32).unwrap_or('\0'))),
        WM_ACTIVATE => with(|p| {
            if wp & 0xFFFF != WA_INACTIVE as usize {
                p.active = true;
            } else if p.active && p.done.is_none() {
                p.finish(false); // clicked elsewhere
            }
        }),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    };
    if redraw.is_some() {
        with(|p| if p.done.is_none() { p.draw() });
    }
    0
}

/// Opens the picker above `owner` and waits; `preview` is called with every colour shown so the widget can follow.
/// Some(colour) on Save, None on cancel (the original colour has been previewed back by then).
pub fn pick(owner: HWND, current: [f32; 3], scale: f32, preview: fn([f32; 3])) -> Option<[f32; 3]> {
    let font = FontVec::try_from_vec(std::fs::read(FONT).ok()?).ok()?;
    let mut picker = Picker::new(Look { color: current, font, scale }, current, preview);
    let (w, h) = picker.size();
    unsafe {
        let class = wide("TrayMouseColorPicker");
        let inst = GetModuleHandleW(null_mut());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: inst,
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..zeroed()
        };
        RegisterClassW(&wc); // fails harmlessly when already registered by an earlier pick

        // centred over the widget, just above the taskbar, kept on the monitor
        let o = rect(owner);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST), &mut mi);
        let work = mi.rcWork;
        let x = ((o.left + o.right) / 2 - w as i32 / 2).clamp(work.left, work.right - w as i32);
        let y = (work.bottom - h as i32).max(work.top);

        picker.hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class.as_ptr(),
            wide("Mouse color").as_ptr(),
            WS_POPUP,
            x, y, w as i32, h as i32,
            owner, null_mut(), inst, null_mut(),
        );
        if picker.hwnd.is_null() {
            return None;
        }
        let hwnd = picker.hwnd;
        PICKER.with(|p| *p.borrow_mut() = Some(picker));
        with(|p| p.draw());
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);

        let mut msg: MSG = zeroed();
        while with(|p| p.done.is_none()).unwrap_or(false) {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                0 => {
                    PostQuitMessage(msg.wParam as i32); // let the app's own loop see the quit too
                    break;
                }
                -1 => break,
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        let result = PICKER.with(|p| p.borrow_mut().take()).and_then(|p| p.done.flatten());
        DestroyWindow(hwnd);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips() {
        for c in [[150.0, 140.0, 255.0], [255.0, 0.0, 0.0], [0.0, 0.0, 0.0], [41.0, 125.0, 158.0], [128.0; 3]] {
            let (h, s, v) = rgb_to_hsv(c, 42.0);
            assert_eq!(hsv_to_rgb(h, s, v), c, "{c:?}");
        }
        assert_eq!(rgb_to_hsv([128.0; 3], 42.0).0, 42.0, "grey keeps the slider's hue");
    }

    #[test]
    fn typing_sets_a_channel() {
        let font = FontVec::try_from_vec(std::fs::read(FONT).unwrap()).unwrap();
        let mut p = Picker::new(Look { color: COLOR, font, scale: 1.0 }, COLOR, |_| {});
        p.focus_field(1);
        "300".chars().for_each(|c| p.char(c)); // replaces "140", clamps to 255
        p.commit_field();
        assert_eq!(p.rgb(), [150.0, 255.0, 255.0]);
        p.finish(false);
        assert_eq!(p.done, Some(None));
    }

    #[test]
    #[ignore = "writes %TEMP%/traymouse_picker.ppm to look at"]
    fn picker_preview() {
        let font = FontVec::try_from_vec(std::fs::read(FONT).unwrap()).unwrap();
        let mut p = Picker::new(Look { color: COLOR, font, scale: 1.5 }, [41.0, 125.0, 158.0], |_| {});
        p.hover = (190.0, 324.0);
        let c = p.render();
        let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
        for px in &c.px {
            let bg = 200.0 / 255.0 * (1.0 - px[3]); // over a light grey desktop
            out.extend(px[..3].iter().map(|v| ((v + bg) * 255.0).round().clamp(0.0, 255.0) as u8));
        }
        std::fs::write(std::env::temp_dir().join("traymouse_picker.ppm"), out).unwrap();
    }
}

#[cfg(test)]
mod live {
    use super::*;
    #[test]
    #[ignore = "opens the real picker over the running widget for 4 s"]
    fn opens_over_widget() {
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(4));
            unsafe {
                let w = FindWindowW(wide("TrayMouseColorPicker").as_ptr(), null_mut());
                PostMessageW(w, WM_KEYDOWN, VK_ESCAPE as usize, 0);
            }
        });
        unsafe { windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let owner = unsafe { FindWindowW(wide("TrayMouseBattery").as_ptr(), null_mut()) };
        assert!(!owner.is_null(), "widget not running");
        let scale = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.0;
        assert_eq!(pick(owner, [41.0, 125.0, 158.0], scale, |_| {}), None);
    }
}
