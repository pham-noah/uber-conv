//! Motion: the app's high-craft transitions.
//!
//! Ten small, reusable effects, all driven by real state rather than a fixed
//! intro: a theme change wipes from the button that caused it, digits roll,
//! finished text decodes, a dragged row lifts and leaves a gap, family icons
//! fan out on hover, notices pile up, a row can be swiped to delete, the done
//! tick draws itself, hovering a capability card gives it depth, and a removed
//! row folds away before the list closes.
//!
//! Time-based drawings (wipe, drawn tick, decode) keep their start [`Instant`]
//! in a small static map keyed by a stable id and ask the window for the next
//! animation frame while they are running. Style transitions (odometer, fan-out,
//! depth, toast, collapse) use GPUI's own `with_animation`, keyed on the value
//! that changed so a fresh change restarts the animation.

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use gpui::{
    canvas, div, point, prelude::*, px, rgb, Animation, AnimationExt, AnyElement, Bounds,
    PathBuilder, Pixels, Rgba, SharedString, Styled, Window,
};

// ─────────────────────────── easing ───────────────────────────

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

// ─────────────────────────── odometer ───────────────────────────

const ODO_MS: u64 = 220;

fn odo_cache() -> &'static Mutex<HashMap<(String, usize), char>> {
    static CACHE: OnceLock<Mutex<HashMap<(String, usize), char>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A number whose digits roll into place when they change.
///
/// `id` must be stable per readout (one per row/footer); the cache remembers
/// the digit each column showed last frame, so only the columns that changed
/// get an animation — the ones digit rolls every step, the tens digit only
/// when it carries.
pub fn odometer(id: &str, text: &str, size_px: f32, color: Rgba) -> AnyElement {
    let line = (size_px * 1.35).round();
    let mut cache = odo_cache().lock().unwrap();
    let mut cells: Vec<AnyElement> = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        if ch.is_ascii_digit() {
            let key = (id.to_string(), i);
            let prev = match cache.get(&key).copied() {
                Some(p) if p != ch => {
                    cache.insert(key, ch);
                    Some(p)
                }
                Some(_) => None,
                None => {
                    cache.insert(key, ch);
                    None
                }
            };
            let w = (size_px * 0.64).max(6.0).round();
            let cur = SharedString::from(ch.to_string());
            let cell = match prev {
                Some(p) => {
                    let old = SharedString::from(p.to_string());
                    let column = div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w(px(w))
                        .child(
                            div()
                                .h(px(line))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(old),
                        )
                        .child(
                            div()
                                .h(px(line))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(cur),
                        );
                    let anim_id = SharedString::from(format!("odo-{id}-{i}-{p}-{ch}"));
                    div()
                        .relative()
                        .flex_none()
                        .w(px(w))
                        .h(px(line))
                        .overflow_hidden()
                        .child(column.with_animation(
                            anim_id,
                            Animation::new(Duration::from_millis(ODO_MS)).with_easing(ease_out_cubic),
                            move |el, d| el.top(px(-d * line)),
                        ))
                        .into_any_element()
                }
                None => div()
                    .flex_none()
                    .w(px(w))
                    .h(px(line))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(cur)
                    .into_any_element(),
            };
            cells.push(cell);
        } else if ch == ' ' {
            cells.push(
                div()
                    .flex_none()
                    .w(px((size_px * 0.34).round()))
                    .into_any_element(),
            );
        } else {
            cells.push(
                div()
                    .h(px(line))
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(SharedString::from(ch.to_string()))
                    .into_any_element(),
            );
        }
    }
    drop(cache);
    div()
        .flex()
        .items_center()
        .text_size(px(size_px))
        .text_color(color)
        .child(
            div()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .children(cells),
        )
        .into_any_element()
}

// ─────────────────────────── text decode ───────────────────────────

struct DecodeAnim {
    target: String,
    start: Instant,
}

fn decode_cache() -> &'static Mutex<HashMap<String, DecodeAnim>> {
    static CACHE: OnceLock<Mutex<HashMap<String, DecodeAnim>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn decode_duration(len: usize) -> Duration {
    Duration::from_millis((200 + 14 * len as u64).min(620))
}

const SCRAMBLE: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789#%&*+=";

fn scramble_char(i: usize, tick: u64, seed: usize) -> char {
    let mut x = (i as u64)
        .wrapping_mul(6364136223846793005)
        .wrapping_add(tick.wrapping_mul(1442695040888963407))
        .wrapping_add(seed as u64);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    SCRAMBLE[(x as usize) % SCRAMBLE.len()] as char
}

/// The string shown `p` (0..1) of the way through a decode, `tick` advancing
/// with time so unresolved letters keep changing until they settle.
pub fn decode_at(target: &str, p: f32, tick: u64) -> String {
    let chars: Vec<char> = target.chars().collect();
    let n = chars.len();
    if n == 0 {
        return String::new();
    }
    let mut out = String::with_capacity(target.len());
    for (i, &ch) in chars.iter().enumerate() {
        let settle = 0.18 + 0.72 * (i as f32 / n as f32);
        if p >= settle || !ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else {
            out.push(scramble_char(i, tick, n));
        }
    }
    out
}

/// `target`, scrambling in before it resolves the first time it is shown under
/// `id` (and again whenever it changes). Call `any_decoding()` in `render` to
/// keep frames coming while it runs.
pub fn decode(id: &str, target: &str) -> String {
    let mut map = decode_cache().lock().unwrap();
    let now = Instant::now();
    let fresh = match map.get(id) {
        Some(e) if e.target == target => false,
        _ => {
            if map.len() > 400 {
                map.clear();
            }
            map.insert(
                id.to_string(),
                DecodeAnim {
                    target: target.to_string(),
                    start: now,
                },
            );
            true
        }
    };
    if fresh {
        return decode_at(target, 0.0, 0);
    }
    let entry = map.get(id).unwrap();
    let dur = decode_duration(target.chars().count());
    let elapsed = now.saturating_duration_since(entry.start);
    if elapsed >= dur {
        return target.to_string();
    }
    let p = elapsed.as_secs_f32() / dur.as_secs_f32();
    decode_at(target, p, (elapsed.as_millis() / 45) as u64)
}

pub fn any_decoding() -> bool {
    let map = decode_cache().lock().unwrap();
    map.values().any(|e| {
        e.start.elapsed() < decode_duration(e.target.chars().count())
    })
}

// ─────────────────────────── drawn checkmark ───────────────────────────

const CHECK_SECS: f32 = 0.46;

fn check_cache() -> &'static Mutex<HashMap<String, Instant>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn check_start(key: &str) -> Instant {
    let mut map = check_cache().lock().unwrap();
    if map.len() > 600 {
        map.clear();
    }
    *map.entry(key.to_string()).or_insert_with(Instant::now)
}

/// A circle that closes and a tick that draws itself.
pub fn drawn_check(key: &str, size_px: f32, color: Rgba) -> AnyElement {
    let key = key.to_string();
    let side = px(size_px);
    div()
        .flex_none()
        .size(side)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                    let start = check_start(&key);
                    let t = start.elapsed().as_secs_f32() / CHECK_SECS;
                    if t < 1.0 {
                        window.request_animation_frame();
                    }
                    // At t >= 1 the tick stays drawn: the done state keeps it.
                    draw_check(bounds, t.clamp(0.0, 1.0), color, window);
                },
            )
            .size(side),
        )
        .into_any_element()
}

fn draw_check(bounds: Bounds<Pixels>, t: f32, color: Rgba, window: &mut Window) {
    let w = f32::from(bounds.size.width).max(1.0);
    let h = f32::from(bounds.size.height).max(1.0);
    let side = w.min(h);
    let cx = f32::from(bounds.origin.x) + w / 2.0;
    let cy = f32::from(bounds.origin.y) + h / 2.0;
    let r = side * 0.43;

    // First 48% closes the circle, the rest draws the tick.
    let circle_p = (t / 0.48).clamp(0.0, 1.0);
    if circle_p > 0.0 {
        let swept = std::f32::consts::TAU * ease_out_cubic(circle_p);
        let steps = 36;
        let mut pts: Vec<gpui::Point<Pixels>> = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = -std::f32::consts::FRAC_PI_2 + swept * (i as f32 / steps as f32);
            pts.push(point(
                px(cx + r * a.cos()),
                px(cy + r * a.sin()),
            ));
        }
        let mut pb = PathBuilder::stroke(px((side * 0.09).max(1.2)));
        pb.add_polygon(&pts, false);
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }

    let tick_p = ((t - 0.44) / 0.56).clamp(0.0, 1.0);
    if tick_p > 0.0 {
        let unit = side / 16.0;
        let a = point(px(cx - 4.2 * unit), px(cy + 0.4 * unit));
        let b = point(px(cx - 1.2 * unit), px(cy + 3.4 * unit));
        let c = point(px(cx + 4.6 * unit), px(cy - 3.0 * unit));
        let l1 = ((f32::from(b.x - a.x)).powi(2) + (f32::from(b.y - a.y)).powi(2)).sqrt();
        let l2 = ((f32::from(c.x - b.x)).powi(2) + (f32::from(c.y - b.y)).powi(2)).sqrt();
        let drawn = (l1 + l2) * ease_out_cubic(tick_p);
        let mut pts = vec![a];
        if drawn <= l1 {
            let k = if l1 > 0.0 { drawn / l1 } else { 0.0 };
            pts.push(point(
                px(f32::from(a.x) + f32::from(b.x - a.x) * k),
                px(f32::from(a.y) + f32::from(b.y - a.y) * k),
            ));
        } else {
            pts.push(b);
            let k = if l2 > 0.0 { ((drawn - l1) / l2).min(1.0) } else { 0.0 };
            pts.push(point(
                px(f32::from(b.x) + f32::from(c.x - b.x) * k),
                px(f32::from(b.y) + f32::from(c.y - b.y) * k),
            ));
        }
        let mut pb = PathBuilder::stroke(px((side * 0.11).max(1.4)));
        pb.add_polygon(&pts, false);
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }
}

// ─────────────────────────── theme wipe ───────────────────────────

pub const WIPE_SECS: f32 = 0.52;

/// The old palette's ink covers everything outside a circle growing from
/// `origin`; inside it the new theme shows through. Drawn above the whole
/// window for [`WIPE_SECS`], then it removes itself.
pub fn wipe_overlay(
    old_light: bool,
    started: Instant,
    origin: gpui::Point<Pixels>,
) -> AnyElement {
    let ink = if old_light {
        rgb(0xf3f4fa)
    } else {
        rgb(0x0a0a12)
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                    let t = started.elapsed().as_secs_f32() / WIPE_SECS;
                    if t >= 1.0 {
                        return;
                    }
                    window.request_animation_frame();
                    let p = ease_in_out_cubic(t);
                    let x0 = f32::from(bounds.origin.x);
                    let y0 = f32::from(bounds.origin.y);
                    let x1 = x0 + f32::from(bounds.size.width);
                    let y1 = y0 + f32::from(bounds.size.height);
                    let ox = f32::from(origin.x);
                    let oy = f32::from(origin.y);
                    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
                    let far = corners
                        .iter()
                        .map(|(x, y)| ((x - ox).powi(2) + (y - oy).powi(2)).sqrt())
                        .fold(0.0f32, f32::max);
                    let r = far * p;
                    let mut pb = PathBuilder::fill();
                    // Outer window rectangle plus the growing circle: even-odd
                    // fill leaves the circle as a hole for the new theme.
                    pb.add_polygon(
                        &[
                            point(px(x0), px(y0)),
                            point(px(x1), px(y0)),
                            point(px(x1), px(y1)),
                            point(px(x0), px(y1)),
                        ],
                        true,
                    );
                    if r > 0.5 {
                        let steps = 72;
                        let circle: Vec<gpui::Point<Pixels>> = (0..steps)
                            .map(|i| {
                                let a = std::f32::consts::TAU * i as f32 / steps as f32;
                                point(px(ox + r * a.cos()), px(oy + r * a.sin()))
                            })
                            .collect();
                        pb.add_polygon(&circle, true);
                    }
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, ink);
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

// ─────────────────────────── measured row height ───────────────────────────

fn heights() -> &'static Mutex<HashMap<u64, f32>> {
    static H: OnceLock<Mutex<HashMap<u64, f32>>> = OnceLock::new();
    H.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Remembers the last laid-out height of a row card, so a delete can fold that
/// exact height to zero. Draw it as a zero-interaction canvas inside the card.
pub fn measure_row(id: u64) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(
            canvas(
                move |bounds: Bounds<Pixels>, _, _| {
                    let h = f32::from(bounds.size.height);
                    if h > 1.0 {
                        heights().lock().unwrap().insert(id, h);
                    }
                },
                |_, _, _, _| {},
            )
            .size_full(),
        )
        .into_any_element()
}

pub fn measured_height(id: u64) -> Option<f32> {
    heights().lock().unwrap().get(&id).copied()
}

// ─────────────────────────── small shared styles ───────────────────────────

/// The status row's animated number, kept the same weight/size as its sentence.
pub fn pct_label(id: &str, pct: u32, size_px: f32, color: Rgba) -> AnyElement {
    odometer(id, &format!("{pct}%"), size_px, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easings_stay_in_range() {
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            for f in [ease_out_cubic(t), ease_in_out_cubic(t)] {
                assert!((0.0..=1.0).contains(&f), "easing out of range: {f}");
            }
        }
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
    }

    #[test]
    fn decode_is_exact_at_the_ends() {
        let target = "Saved as photo.jpg";
        assert_eq!(decode_at(target, 0.0, 0).len(), target.len());
        assert_eq!(decode_at(target, 1.0, 0), target);
        // Spaces never turn into symbols: the words stay readable.
        let early = decode_at(target, 0.2, 3);
        let spaces: Vec<usize> = early
            .char_indices()
            .filter(|(_, c)| *c == ' ')
            .map(|(i, _)| i)
            .collect();
        let want: Vec<usize> = target
            .char_indices()
            .filter(|(_, c)| *c == ' ')
            .map(|(i, _)| i)
            .collect();
        assert_eq!(spaces, want);
        assert_ne!(early, target);
    }

    #[test]
    fn decode_resolves_left_to_right() {
        let target = "abcdefghijkl";
        let p = 0.6;
        let mid = decode_at(target, p, 0);
        // Every char before the first unresolved one is already the target's.
        let resolved_prefix = mid
            .chars()
            .zip(target.chars())
            .take_while(|(a, b)| a == b)
            .count();
        assert!(resolved_prefix >= 5, "nothing resolved yet: {mid}");
        assert!(resolved_prefix < target.len(), "everything resolved too soon");
    }

    #[test]
    fn decode_duration_scales_and_caps() {
        assert!(decode_duration(1) < decode_duration(10));
        assert_eq!(decode_duration(10_000), Duration::from_millis(620));
    }
}
