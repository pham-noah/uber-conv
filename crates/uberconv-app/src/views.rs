//! Rendering.

use std::collections::BTreeMap;

use gpui::{
    div, linear_color_stop, linear_gradient, list, prelude::*, px, relative, rgb, Animation,
    AnimationExt, AnyElement, ClickEvent, Context, ExternalPaths, FontWeight, ListState,
    MouseButton, Pixels, Point, ScrollHandle, SharedString, Window, WindowAppearance,
};
use uberconv_core::{Family, Format};

use crate::{
    actions::*,
    app::{self, ConverterApp, Filter, Item, Relevant, RowSwipe, SortKey, State, SWIPE_COMMIT},
    assets::FONT_FAMILY,
    files,
    motion,
    settings::{OutputMode, ThemeChoice},
    theme as th,
    ui::*,
};

impl ConverterApp {
    // ───────────────────────── header ─────────────────────────

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (dot, label, hint) = if self.ffmpeg {
            (
                th::good(),
                "FFmpeg ready",
                "FFmpeg found: audio and video conversion is available.",
            )
        } else {
            (
                th::bad(),
                "FFmpeg missing",
                "Audio and video need FFmpeg. Put the ffmpeg binary next to the app, or set UBERCONV_FFMPEG.",
            )
        };
        let open = self.settings_open;
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(logo_badge(44.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child("uberconv"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(th::muted())
                            .child("Convert anything to anything"),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .id("ffmpeg-pill")
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(12.))
                    .py(px(6.))
                    .rounded_full()
                    .bg(th::wash())
                    .border_1()
                    .border_color(th::line())
                    .text_xs()
                    .text_color(th::muted())
                    .tooltip(tip(hint))
                    .child(div().size(px(7.)).rounded_full().bg(dot))
                    .child(label),
            )
            .when_some(self.watch.as_ref().map(|w| w.dir.clone()), |d, dir| {
                d.child(
                    div()
                        .id("watch-pill")
                        .flex()
                        .items_center()
                        .gap_2()
                        .px(px(12.))
                        .py(px(6.))
                        .rounded_full()
                        .bg(th::with_alpha(th::CYAN, 0x20))
                        .border_1()
                        .border_color(th::with_alpha(th::CYAN, 0x60))
                        .text_xs()
                        .text_color(gpui::rgb(th::CYAN))
                        .tooltip(tip(format!(
                            "Watching {} — new files convert as they arrive",
                            dir.display()
                        )))
                        .child(div().size(px(7.)).rounded_full().bg(gpui::rgb(th::CYAN)))
                        .child("Watching a folder"),
                )
            })
            .child(
                // Theme, one click, right in the header — the icons were already
                // shipped but only reachable two clicks into Settings.
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .p(px(2.))
                    .rounded_lg()
                    .bg(th::wash())
                    .border_1()
                    .border_color(th::line())
                    .child(theme_button(
                        "theme-auto",
                        "icons/monitor.svg",
                        ThemeChoice::Auto,
                        self.settings.theme,
                        cx,
                    ))
                    .child(theme_button(
                        "theme-dark",
                        "icons/moon.svg",
                        ThemeChoice::Dark,
                        self.settings.theme,
                        cx,
                    ))
                    .child(theme_button(
                        "theme-light",
                        "icons/sun.svg",
                        ThemeChoice::Light,
                        self.settings.theme,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("help-btn")
                    .tab_index(0)
                    .size(px(28.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(th::muted())
                    .border_1()
                    .border_color(th::line())
                    .hover(|s| s.bg(th::wash_hi()).text_color(th::text()))
                    .tooltip(tip("Keyboard shortcuts  (F1)"))
                    .when(self.help_open, |b| {
                        b.bg(th::wash_hi()).text_color(th::text())
                    })
                    .child("?")
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_help(cx))),
            )
            .child(
                icon_button(
                    "settings-btn",
                    "icons/settings.svg",
                    format!("Settings  ({}, )", mod_key()),
                )
                .when(open, |b| b.bg(th::wash_hi()))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_settings(cx))),
            )
    }

    // ───────────────────────── drop zone ─────────────────────────

    fn render_drop_zone(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let badge = if compact { 36. } else { 56. };
        // Outer 1px gradient ring + inner panel = gradient border.
        div()
            .id("drop-zone")
            .tab_index(0)
            .p(px(1.))
            .rounded(px(20.))
            .cursor_pointer()
            .bg(linear_gradient(
                135.,
                linear_color_stop(th::with_alpha(th::VIOLET, 0x66), 0.),
                linear_color_stop(th::with_alpha(th::CYAN, 0x33), 1.),
            ))
            .focus(|s| s.bg(th::brand(135.)))
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(th::brand(135.)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.add_paths(paths.paths().to_vec(), cx);
            }))
            .on_click(cx.listener(|this, _, _, cx| this.open_dialog(cx)))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .rounded(px(19.))
                    .bg(th::panel())
                    .when(compact, |d| d.flex_row().py(px(14.)))
                    .when(!compact, |d| d.flex_col().py(px(30.)))
                    .child(
                        div()
                            .size(px(badge))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(th::brand(135.))
                            .shadow_md()
                            .child(icon("icons/upload.svg", badge * 0.46, rgb(0xffffff))),
                    )
                    .when(compact, |d| {
                        d.child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Drop more files or folders, or click to browse"),
                        )
                    })
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Drop files or folders to convert"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(th::muted())
                                .child(format!("or click to browse · {}O", mod_key())),
                        )
                    }),
            )
    }

    // ───────────────────────── empty state ─────────────────────────

    fn render_capabilities(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let hovered_family = self.hover_family;
        let cards: Vec<AnyElement> = [
            Family::Image,
            Family::Audio,
            Family::Video,
            Family::Data,
            Family::Text,
            Family::Archive,
        ]
        .into_iter()
        .map(|fam| {
            let color = th::family_color(fam);
            let needs_ffmpeg = matches!(fam, Family::Audio | Family::Video) && !self.ffmpeg;
            let names: Vec<&str> = Format::ALL
                .iter()
                .filter(|f| f.family() == fam)
                .map(|f| f.name())
                .collect();
            let focused = hovered_family == Some(fam);
            // Carousel depth: with one card under the pointer the others step
            // back (dim, sit lower), and that card lifts to the front.
            let (target_opacity, target_top) = match hovered_family {
                None => (1.0, 0.0),
                Some(_) if focused => (1.0, -2.0),
                Some(_) => (0.5, 4.0),
            };
            let depth_id = SharedString::from(format!(
                "depth-{}-{}",
                fam.name(),
                hovered_family.map(|f| f.name()).unwrap_or("-")
            ));
            let card = div()
                .id(SharedString::from(format!("cap-{}", fam.name())))
                .relative()
                .flex_1()
                .min_w(px(150.))
                .max_w(px(320.))
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_xl()
                .bg(th::panel())
                .border_1()
                .border_color(if focused {
                    th::with_alpha(color, 0x99)
                } else {
                    th::line()
                })
                .when(focused, |d| d.shadow_lg())
                .when(needs_ffmpeg, |d| d.opacity(0.6))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered {
                        if this.hover_family != Some(fam) {
                            this.hover_family = Some(fam);
                            cx.notify();
                        }
                    } else if this.hover_family == Some(fam) {
                        this.hover_family = None;
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(fan_icon(fam, color, focused))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(fam.name()),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(if needs_ffmpeg { th::bad() } else { th::muted() })
                        .child(SharedString::from(if needs_ffmpeg {
                            "Needs FFmpeg".to_string()
                        } else {
                            names.join(" · ")
                        })),
                );
            card.with_animation(
                depth_id,
                Animation::new(std::time::Duration::from_millis(170))
                    .with_easing(motion::ease_out_cubic),
                move |el, d| {
                    el.opacity(1.0 + (target_opacity - 1.0) * d)
                        .top(px(target_top * d))
                },
            )
            .into_any_element()
        })
        .collect();

        let k = mod_key();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_label("WHAT IT CAN CONVERT"))
            .child(div().flex().flex_wrap().gap_3().children(cards))
            .child(
                div()
                    .text_xs()
                    .text_color(th::faint())
                    .child(format!("{k}O open files   ·   {k}Enter convert all   ·   {k}Z undo   ·   {k}, settings   ·   Tab to move around")),
            )
    }

    // ───────────────────────── bulk bar ─────────────────────────

    /// "Set all to…" (formats that at least two files can become) and sorting.
    fn render_bulk_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.items.len() < 2 {
            return None;
        }
        let busy = self.busy;
        // While converting the bar stays (dimmed, inert) so the list below doesn't jump.
        let eligible: Vec<&Item> = self
            .items
            .iter()
            .filter(|i| {
                self.shown(i)
                    && (busy || !i.in_flight())
                    && i.from.is_some()
                    && !i.targets.is_empty()
            })
            .collect();
        let mut counts: BTreeMap<Format, usize> = BTreeMap::new();
        for item in &eligible {
            for &t in &item.targets {
                *counts.entry(t).or_default() += 1;
            }
        }
        // Only formats that apply to at least two files; "all" with one is noise.
        let mut ranked: Vec<(Format, usize)> =
            counts.into_iter().filter(|(_, n)| *n >= 2).collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked.truncate(12);
        let total = eligible.len();

        let chips: Vec<AnyElement> = ranked
            .into_iter()
            .map(|(fmt, n)| {
                let all_selected = eligible.iter().all(|i| i.is_selected(fmt));
                format_chip(
                    SharedString::from(format!("bulk-{}", fmt.ext())),
                    fmt,
                    all_selected,
                    false,
                )
                .tooltip(tip(format!(
                    "Convert {n} of {total} file{} to {}",
                    if n == 1 { "" } else { "s" },
                    fmt.name()
                )))
                .when(!busy, |c| {
                    c.on_click(cx.listener(move |this, _, _, cx| this.set_all(fmt, cx)))
                })
                .into_any_element()
            })
            .collect();
        if chips.is_empty() {
            return None;
        }

        // Many images, one document: it belongs with the bulk verbs, not down
        // in the footer where it made the row of buttons run off the window.
        let images = self
            .items
            .iter()
            .filter(|i| i.from.is_some_and(|f| f.family() == Family::Image) && !i.in_flight())
            .count();
        let combine = (images >= 2 && !busy && self.summary.is_none()).then(|| {
            ghost_button(
                "combine-pdf",
                format!("Combine {images} into PDF"),
                "icons/layers.svg",
            )
            .tooltip(tip("One page per image, in queue order"))
            .on_click(cx.listener(|this, _, _, cx| this.combine_into_pdf(cx)))
        });

        Some(
            div()
                .flex()
                .items_start()
                .gap_3()
                .px_3()
                .py(px(10.))
                .rounded_xl()
                .bg(th::wash())
                .border_1()
                .border_color(th::line())
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_start()
                        .gap_3()
                        .when(busy, |d| d.opacity(0.45))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .pt(px(4.))
                                .flex_none()
                                .child(icon("icons/layers.svg", 14., th::muted()))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(th::muted())
                                        .child(match self.multi.len() {
                                            0 => "Set all to".to_string(),
                                            n => format!("Set {n} picked to"),
                                        }),
                                ),
                        )
                        .child(div().flex_1().flex().flex_wrap().gap_2().children(chips))
                        .children(combine),
                )
                .into_any_element(),
        )
    }

    /// Search box: a plain field, styled like the rest of the bar.
    fn render_search(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let focused = self.search_focus.is_focused(window);
        let empty = self.query.is_empty();
        div()
            .id("search")
            .tab_index(0)
            .track_focus(&self.search_focus)
            .w(px(190.))
            .h(px(26.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px(px(8.))
            .rounded_md()
            .border_1()
            .border_color(if focused {
                th::with_alpha(th::VIOLET, 0xaa)
            } else {
                th::line()
            })
            .bg(th::wash())
            .cursor_text()
            .text_xs()
            .on_click(cx.listener(|this, _, window, cx| this.focus_search(window, cx)))
            .on_key_down(cx.listener(|this, ev, _window, cx| this.search_key(ev, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .when(empty, |d| d.text_color(th::faint()))
                    .child(if empty {
                        SharedString::from("Search files…")
                    } else {
                        SharedString::from(self.query.clone())
                    }),
            )
            .when(empty, |d| {
                d.child(
                    div()
                        .flex_none()
                        .px(px(4.))
                        .rounded(px(3.))
                        .border_1()
                        .border_color(th::line())
                        .text_color(th::faint())
                        .child("/"),
                )
            })
            .when(!empty, |d| {
                d.child(
                    icon_button("search-clear", "icons/x.svg", "Clear the search").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.query.clear();
                            this.rebuild_visible_public();
                            cx.notify();
                        }),
                    ),
                )
            })
            .into_any_element()
    }

    /// Filters and sort, above the queue. The list, the footer count, the
    /// scrollbar and "convert all" all follow what is picked here.
    fn render_queue_bar(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.items.len() < 2 {
            return None;
        }
        let mut families: Vec<Family> = Vec::new();
        for item in &self.items {
            if let Some(fam) = item.from.map(|f| f.family()) {
                if !families.contains(&fam) {
                    families.push(fam);
                }
            }
        }
        families.sort_by_key(|f| f.name());

        let mut chips: Vec<AnyElement> = vec![seg_button(
            "filter-all".into(),
            format!("All {}", self.items.len()),
            self.filter == Filter::All,
        )
        .on_click(cx.listener(|this, _, _, cx| this.set_filter(Filter::All, cx)))
        .into_any_element()];
        for fam in families {
            let n = self
                .items
                .iter()
                .filter(|i| i.from.is_some_and(|f| f.family() == fam))
                .count();
            if n == 0 {
                continue;
            }
            chips.push(
                seg_button(
                    SharedString::from(format!("filter-{}", fam.name())),
                    format!("{} {n}", fam.name()),
                    self.filter == Filter::Family(fam),
                )
                .on_click(
                    cx.listener(move |this, _, _, cx| this.set_filter(Filter::Family(fam), cx)),
                )
                .into_any_element(),
            );
        }
        let failed = self
            .items
            .iter()
            .filter(|i| matches!(i.state, State::Failed(_)))
            .count();
        if failed > 0 {
            chips.push(
                seg_button(
                    SharedString::from("filter-failed"),
                    format!("Failed {failed}"),
                    self.filter == Filter::Failed,
                )
                .on_click(cx.listener(|this, _, _, cx| this.set_filter(Filter::Failed, cx)))
                .into_any_element(),
            );
        }

        // Built before the sort closures take their borrow of `cx`.
        let search = self.render_search(window, cx);

        let sort_button = |key: SortKey, label: &'static str, hint: &'static str| {
            let active = self.sort.filter(|(k, _)| *k == key);
            let text = match active {
                Some((_, false)) => format!("{label} ↑"),
                Some((_, true)) => format!("{label} ↓"),
                None => label.to_string(),
            };
            text_button(
                SharedString::from(format!("sort-{label}")),
                text,
                None,
                hint,
            )
            .when(active.is_some(), |b| {
                b.text_color(th::text()).bg(th::wash_hi())
            })
            .on_click(cx.listener(move |this, _, _, cx| this.sort_by(key, cx)))
        };

        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px(px(2.))
                .child(search)
                .when(self.filter != Filter::All || !self.query.is_empty(), |d| {
                    d.child(div().text_xs().text_color(th::faint()).child(format!(
                        "Showing {} of {} files",
                        self.visible.len(),
                        self.items.len()
                    )))
                })
                .child(div().flex_1())
                .child(div().flex().items_center().gap_1().children(chips))
                .child(div().w(px(1.)).h(px(16.)).bg(th::line()))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(th::muted())
                                .pr_1()
                                .child("Sort"),
                        )
                        .child(sort_button(
                            SortKey::Name,
                            "Name",
                            "Sort by file name (click again to reverse)",
                        ))
                        .child(sort_button(SortKey::Size, "Size", "Sort by file size"))
                        .child(sort_button(SortKey::Type, "Type", "Group by file type")),
                )
                .into_any_element(),
        )
    }

    // ───────────────────────── queue ─────────────────────────

    /// (top, height) of a scrollbar thumb for `handle`, or None if nothing scrolls.
    fn scroll_thumb(handle: &ScrollHandle) -> Option<(f32, f32)> {
        let max = f32::from(handle.max_offset().height);
        let view = f32::from(handle.bounds().size.height);
        let offset = -f32::from(handle.offset().y);
        if max > 1.0 && view > 0.0 {
            let thumb = (view * view / (view + max)).clamp(36.0, view);
            let top = (offset / max).clamp(0.0, 1.0) * (view - thumb);
            Some((top, thumb))
        } else {
            None
        }
    }

    /// (top, height) of the thumb for the virtualised queue.
    ///
    /// GPUI's list only knows the heights of rows it has measured, so pixel
    /// totals are wrong for long queues. Position the thumb by item index and
    /// estimate row height from the rows already scrolled past instead.
    fn list_thumb(list: &ListState, len: usize) -> Option<(f32, f32)> {
        let view = f32::from(list.viewport_bounds().size.height);
        if len == 0 || view <= 0.0 {
            return None;
        }
        let top_item = list.logical_scroll_top();
        let above_px = -f32::from(list.scroll_px_offset_for_scrollbar().y); // measured rows above the viewport
        let avg = if top_item.item_ix > 3 {
            (above_px / top_item.item_ix as f32).max(40.0)
        } else {
            240.0
        };
        let est_total = avg * len as f32;
        if est_total <= view * 1.02 {
            return None; // everything fits
        }
        let thumb = (view * view / est_total).clamp(36.0, view);
        let position =
            top_item.item_ix as f32 + (f32::from(top_item.offset_in_item) / avg).clamp(0.0, 1.0);
        let last = (len as f32 - view / avg).max(1.0);
        let top = (position / last).clamp(0.0, 1.0) * (view - thumb);
        Some((top, thumb))
    }

    /// Only the visible rows are built each frame, so thousands of files stay smooth.
    fn render_queue(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let thumb = Self::list_thumb(&self.list, self.visible.len());
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                list(
                    self.list.clone(),
                    cx.processor(|this, ix: usize, _window, cx| this.render_row(ix, cx)),
                )
                .size_full(),
            )
            .when_some(thumb, |d, (top, height)| {
                d.child(
                    div()
                        .absolute()
                        .top(px(top))
                        .right(px(1.))
                        .w(px(4.))
                        .h(px(height))
                        .rounded_full()
                        .bg(th::with_alpha(th::t().muted, 0x70)),
                )
            })
    }

    fn render_row(&mut self, row: usize, cx: &mut Context<Self>) -> AnyElement {
        ROWS_BUILT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(&ix) = self.visible.get(row) else {
            return div().into_any_element();
        };
        let id = self.items[ix].id;
        let collapsing = self.items[ix].collapsing.is_some();
        let card = self.render_item(&self.items[ix], cx);
        if collapsing {
            // Delete collapse: the row folds to zero height at the exact height
            // it last had, then `finish_collapse` drops it and the list closes.
            let h = motion::measured_height(id).unwrap_or(160.0) + 12.0;
            let anim = Animation::new(std::time::Duration::from_millis(app::COLLAPSE_MS))
                .with_easing(motion::ease_in_out_cubic);
            return div()
                .pr(px(12.))
                .overflow_hidden()
                .child(card)
                .with_animation(
                    SharedString::from(format!("collapse-{id}")),
                    anim,
                    move |el, d| el.h(px(h * (1.0 - d))).opacity(1.0 - d),
                )
                .into_any_element();
        }
        // Drag lift: the list parts around the drop target, opening a cyan
        // line on the side the row will land.
        let gap = |d: gpui::Div| {
            d.child(
                div().h(px(9.)).px(px(12.)).child(
                    div()
                        .h(px(2.))
                        .w_full()
                        .rounded_full()
                        .bg(rgb(th::CYAN)),
                ),
            )
        };
        let gap_before = matches!(self.drag_over, Some((t, false)) if t == id);
        let gap_after = matches!(self.drag_over, Some((t, true)) if t == id);
        div()
            .when(gap_before, gap)
            .child(div().pb(px(12.)).pr(px(12.)).child(card))
            .when(gap_after, gap)
            .into_any_element()
    }

    /// The chevron that opens and closes a row's full format list.
    fn chips_toggle(&self, item: &Item, picked: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = item.id;
        let open = item.chips_open;
        let hidden = item
            .targets
            .iter()
            .filter(|f| !item.is_selected(**f))
            .count();
        text_button(
            SharedString::from(format!("more-{id}")),
            if open {
                "Fewer formats".to_string()
            } else {
                format!("{hidden} more")
            },
            Some(if open {
                "icons/chevron-up.svg"
            } else {
                "icons/chevron-down.svg"
            }),
            if open {
                "Show only the picked formats"
            } else {
                "Show every format this file can become"
            },
        )
        .when(!picked, |b| b.tab_stop(false))
        .on_click(cx.listener(move |this, _, _, cx| this.toggle_chips(id, cx)))
        .into_any_element()
    }

    /// One format chip for a row. Only the picked row's chips are tab stops:
    /// in a long queue, tabbing through every chip of every file is unusable.
    fn target_chip(
        &self,
        item: &Item,
        fmt: Format,
        tab: bool,
        cursor: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item.id;
        let plan = item.from.and_then(|f| self.registry.plan(f, fmt));
        let lossy = plan.as_ref().is_some_and(|p| p.is_lossy());
        let route = plan.map(|p| p.describe()).unwrap_or_default();
        let selected = item.is_selected(fmt);
        format_chip(SharedString::from(format!("chip-{id}-{}", fmt.ext())), fmt, selected, lossy)
            .when(!tab, |c| c.tab_stop(false))
            // The keyboard cursor, so arrows are visible and not a guess.
            .when(cursor, |c| c.border_color(rgb(th::VIOLET)).bg(th::wash_hi()))
            .tooltip(tip(if selected {
                format!("{route}\nClick to drop this output")
            } else {
                format!("{route}\nClick to add this output — a file can be converted to several formats at once")
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_target(id, fmt, cx)))
            .into_any_element()
    }

    fn render_item(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let id = item.id;
        let accent = item
            .from
            .map(|f| th::family_color(f.family()))
            .unwrap_or(th::t().muted);
        let tile_icon = item
            .from
            .map(|f| th::family_icon(f.family()))
            .unwrap_or("icons/file.svg");
        let file_name: String = item
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let mut meta = vec![item
            .from
            .map(|f| f.name().to_string())
            .unwrap_or_else(|| "Unknown type".into())];
        if let Some(sz) = item.size {
            meta.push(files::human_size(sz));
        }

        let plan = match (item.from, item.primary()) {
            (Some(f), Some(t)) => self.registry.plan(f, t),
            _ => None,
        };
        let in_flight = item.in_flight();
        let done = matches!(item.state, State::Done { .. });
        let multi_out = item.selected.len() > 1;
        let picked = self.picked == Some(item.id) || self.in_span(item.id);
        let relevant = Relevant::of(item);
        let has_custom = item.opts.is_some();
        let drag_label = SharedString::from(file_name.clone());
        let options_panel = (item.options_open && relevant.any() && !in_flight)
            .then(|| self.render_item_options(item, &relevant, cx));
        let weak = cx.weak_entity();
        // Swipe: pixels the row is slid left, revealing the delete action.
        let swipe_offset = self
            .swipe
            .filter(|(sid, _)| *sid == id)
            .map(|(_, o)| o)
            .unwrap_or(0.0);
        let lifted = self.dragging == Some(id);

        // (progress fraction, status text, colour, icon)
        let (fraction, status, status_color, status_icon) = match &item.state {
            State::Ready if item.from.is_none() => (
                0.0,
                "Unsupported file type".to_string(),
                th::bad(),
                Some("icons/alert.svg"),
            ),
            State::Ready if item.targets.is_empty() => (
                0.0,
                "Nothing to convert this to".to_string(),
                th::bad(),
                Some("icons/alert.svg"),
            ),
            State::Ready if item.selected.is_empty() => (
                0.0,
                "Pick at least one format".to_string(),
                th::muted(),
                Some("icons/alert.svg"),
            ),
            State::Ready => (0.0, "Ready to convert".to_string(), th::muted(), None),
            State::Queued => (
                0.0,
                "Queued".to_string(),
                th::muted(),
                Some("icons/clock.svg"),
            ),
            State::Running(_) if item.cancelling => (
                if let State::Running(p) = item.state {
                    p
                } else {
                    0.0
                },
                "Cancelling…".to_string(),
                th::warn(),
                None,
            ),
            State::Running(p) => (
                *p,
                format!(
                    "Converting… {}%{}",
                    (p * 100.0) as u32,
                    self.eta()
                        .map(|d| format!(" · ~{} left", short_duration(d)))
                        .unwrap_or_default()
                ),
                rgb(th::BLUE),
                None,
            ),
            State::Done { out, .. } => (
                1.0,
                format!(
                    "Saved as {}",
                    out.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default()
                ),
                th::good(),
                Some("icons/check.svg"),
            ),
            State::Failed(msg) => (
                0.0,
                msg.lines()
                    .next()
                    .unwrap_or("Conversion failed")
                    .to_string(),
                th::bad(),
                Some("icons/alert.svg"),
            ),
            State::Cancelled => (
                0.0,
                "Cancelled".to_string(),
                th::muted(),
                Some("icons/stop.svg"),
            ),
        };

        // "3.3 MB → 512 KB · -85%" once finished
        let size_delta = match (&item.state, item.size) {
            (
                State::Done {
                    out_size: Some(after),
                    ..
                },
                Some(before),
            ) => Some(files::size_change(before, *after)),
            _ => None,
        };

        // With several outputs the single line becomes a per-format tally.
        let status = if multi_out {
            match &item.state {
                State::Done { .. } => format!("Saved {} files", item.parts.len()),
                State::Failed(msg) => msg
                    .lines()
                    .next()
                    .unwrap_or("Conversion failed")
                    .to_string(),
                State::Running(_) | State::Queued => {
                    if item.parts.is_empty() {
                        format!("Converting to {} formats…", item.selected.len())
                    } else {
                        item.parts
                            .iter()
                            .map(|p| {
                                let state = match &p.state {
                                    State::Queued => "queued".to_string(),
                                    State::Running(x) => format!("{}%", (*x * 100.0) as u32),
                                    State::Done { .. } => "done".to_string(),
                                    State::Failed(_) => "failed".to_string(),
                                    State::Cancelled => "cancelled".to_string(),
                                    State::Ready => "…".to_string(),
                                };
                                format!("{} {state}", p.target.name())
                            })
                            .collect::<Vec<_>>()
                            .join(" · ")
                    }
                }
                _ => status,
            }
        } else {
            status
        };
        // A finished row decodes into its "Saved as …" line; a running row's
        // percentage rolls digit by digit instead.
        let status_text = if done {
            motion::decode(&format!("status-{id}"), &status)
        } else {
            status
        };
        let eta_suffix = self
            .eta()
            .map(|d| format!(" · ~{} left", short_duration(d)))
            .unwrap_or_default();
        let status_el: AnyElement = if let State::Running(p) = &item.state {
            if item.cancelling || multi_out {
                div()
                    .child(SharedString::from(status_text))
                    .into_any_element()
            } else {
                let pct = (*p * 100.0).clamp(0.0, 100.0) as u32;
                div()
                    .flex()
                    .items_center()
                    .child("Converting… ")
                    .child(motion::pct_label(&format!("row-{id}"), pct, 12.0, status_color))
                    .when(!eta_suffix.is_empty(), |d| {
                        d.child(SharedString::from(eta_suffix))
                    })
                    .into_any_element()
            }
        } else {
            div()
                .child(SharedString::from(status_text))
                .into_any_element()
        };

        // Formats: the targets you picked stay on the row, the rest of the list
        // is one click away. A row that prints ten formats is a row you scroll
        // past, so the queue reads as a list of decisions, not a wall of chips.
        let mut groups: Vec<(Family, Vec<Format>)> = Vec::new();
        for &f in &item.targets {
            match groups.last_mut() {
                Some((fam, v)) if *fam == f.family() => v.push(f),
                _ => groups.push((f.family(), vec![f])),
            }
        }
        let multi = groups.len() > 1;
        let hidden = item
            .targets
            .iter()
            .filter(|f| !item.is_selected(**f))
            .count();
        let open = item.chips_open;

        // Expanded: every target, grouped by family.
        let mut group_rows: Vec<AnyElement> = Vec::new();
        if open {
            let cursor = if picked { self.chip_cursor } else { None };
            let mut flat = 0usize;
            for (fam, formats) in groups {
                let chips: Vec<AnyElement> = formats
                    .into_iter()
                    .map(|f| {
                        let at = cursor == Some(flat);
                        flat += 1;
                        self.target_chip(item, f, picked, at, cx)
                    })
                    .collect();
                group_rows.push(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .when(multi, |d| {
                            d.child(
                                div()
                                    .w(px(72.))
                                    .flex_none()
                                    .pt(px(5.))
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th::faint())
                                    .child(fam.name().to_uppercase()),
                            )
                        })
                        .child(div().flex_1().flex().flex_wrap().gap_2().children(chips))
                        .into_any_element(),
                );
            }
        }

        // "≈ 340 KB": what this row will cost, before it runs.
        let opts = item.opts.clone().unwrap_or_else(|| self.settings.options());
        let estimate: Option<SharedString> = if in_flight || done || multi_out || open {
            None
        } else {
            item.dims
                .zip(item.primary())
                .and_then(|(dims, to)| files::estimate_size(to, dims, &opts).map(|b| (b, to)))
                .map(|(bytes, to)| {
                    SharedString::from(format!("≈ {} {}", files::human_size(bytes), to.name()))
                })
        };

        let chips_open = open;
        let picked_chips: Vec<AnyElement> = if open {
            Vec::new()
        } else {
            item.selected
                .iter()
                .map(|&f| self.target_chip(item, f, picked, false, cx))
                .collect()
        };

        let mut tags: Vec<AnyElement> = Vec::new();
        if let Some(p) = &plan {
            // No "lossy" tag: every chip carries its own "~", which is where the
            // trade-off belongs once a file has more than one output.
            if p.len() > 1 {
                let via: Vec<&str> = p.steps[..p.len() - 1].iter().map(|s| s.to.name()).collect();
                tags.push(
                    tag(SharedString::from(format!("via-{id}")), format!("via {}", via.join(" → ")), th::t().muted)
                        .tooltip(tip(format!(
                            "There is no direct converter, so the file is converted in {} steps ({}). Temporary files are deleted afterwards.",
                            p.len(),
                            p.describe()
                        )))
                        .into_any_element(),
                );
            }
        }

        if let Some(path) = &item.out_override {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            tags.push(
                tag(
                    SharedString::from(format!("saveas-{id}")),
                    format!("save as {name}"),
                    th::CYAN,
                )
                .tooltip(tip(format!(
                    "Written to {}\nClick to go back to the output folder in Settings.",
                    path.display()
                )))
                .on_click(cx.listener(move |this, _, _, cx| this.clear_out_override(id, cx)))
                .into_any_element(),
            );
        }

        // Controls on the right of the status row.
        let mut actions: Vec<AnyElement> = Vec::new();
        match &item.state {
            State::Queued | State::Running(_) if !item.cancelling => actions.push(
                text_button(
                    SharedString::from(format!("cancel-{id}")),
                    "Cancel",
                    Some("icons/stop.svg"),
                    "Cancel this file",
                )
                .on_click(cx.listener(move |this, _, _, cx| this.cancel_item(id, cx)))
                .into_any_element(),
            ),
            State::Done { .. } => actions.push(
                text_button(
                    SharedString::from(format!("reveal-{id}")),
                    "Show in folder",
                    Some("icons/folder.svg"),
                    "Reveal the converted file",
                )
                .on_click(cx.listener(move |this, _, _, cx| this.reveal(id, cx)))
                .into_any_element(),
            ),
            State::Failed(msg) => {
                if msg.lines().count() > 1 || msg.chars().count() > 70 {
                    actions.push(
                        text_button(
                            SharedString::from(format!("details-{id}")),
                            if item.expanded {
                                "Hide details"
                            } else {
                                "Details"
                            },
                            Some(if item.expanded {
                                "icons/chevron-up.svg"
                            } else {
                                "icons/chevron-down.svg"
                            }),
                            "Show the full error message",
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_details(id, cx)))
                        .into_any_element(),
                    );
                }
                if !self.busy {
                    actions.push(
                        text_button(
                            SharedString::from(format!("retry-{id}")),
                            "Retry",
                            Some("icons/retry.svg"),
                            "Try this file again",
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.retry(id, cx)))
                        .into_any_element(),
                    );
                }
            }
            State::Cancelled if !self.busy => actions.push(
                text_button(
                    SharedString::from(format!("retry-{id}")),
                    "Retry",
                    Some("icons/retry.svg"),
                    "Convert this file again",
                )
                .on_click(cx.listener(move |this, _, _, cx| this.retry(id, cx)))
                .into_any_element(),
            ),
            State::Ready if item.can_start() && !self.busy => {
                // "Save as…" only on the row the keyboard is on: one file, one
                // exact destination, without opening Settings.
                if picked && !multi_out {
                    actions.push(
                        text_button(
                            SharedString::from(format!("saveas-btn-{id}")),
                            "Save as…",
                            Some("icons/folder.svg"),
                            "Choose exactly where this file goes",
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.save_as(id, cx)))
                        .into_any_element(),
                    );
                }
                actions.push(
                    text_button(
                        SharedString::from(format!("go-{id}")),
                        "Convert",
                        Some("icons/play.svg"),
                        "Convert just this file  (Enter)",
                    )
                    .text_color(th::text())
                    .when(!picked, |b| b.tab_stop(false))
                    .on_click(cx.listener(move |this, _, _, cx| this.start(Some(id), cx)))
                    .into_any_element(),
                );
            }
            _ => {}
        }

        let error_box = match (&item.state, item.expanded) {
            (State::Failed(msg), true) => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(th::wash())
                    .border_1()
                    .border_color(th::line())
                    .child(
                        div()
                            .text_xs()
                            .text_color(th::muted())
                            .child(SharedString::from(msg.clone())),
                    )
                    .child(
                        div().flex().child(
                            text_button(
                                SharedString::from(format!("copy-{id}")),
                                "Copy",
                                Some("icons/copy.svg"),
                                "Copy the error to the clipboard",
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.copy_error(id, cx))),
                        ),
                    ),
            ),
            _ => None,
        };

        let card = div()
            .id(SharedString::from(format!("card-{id}")))
            .relative()
            .w_full()
            .left(px(-swipe_offset))
            .flex()
            .flex_col()
            // Tight on purpose: the queue is a list, and a list you can only
            // see three of is a list you scroll instead of reading.
            .gap(px(8.))
            .px(px(14.))
            .py(px(11.))
            .rounded_xl()
            .bg(th::panel())
            .border_1()
            .when(picked, |d| d.border_color(th::with_alpha(th::VIOLET, 0xaa)))
            .when(!picked, |d| d.border_color(th::line()))
            .when(lifted, |d| {
                d.shadow_lg().border_color(rgb(th::CYAN)).opacity(0.86)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                    this.press = Some((id, ev.position));
                    this.pick_with(id, ev.modifiers.shift, cx)
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.swipe.is_some() {
                        this.end_swipe(cx);
                    } else {
                        this.press = None;
                    }
                }),
            )
            .on_drag(RowSwipe { id }, {
                let weak = weak.clone();
                move |_, _, _, cx| {
                    let _ = weak.update(cx, |this, cx| this.begin_swipe(id, cx));
                    cx.new(|_| SwipeGhost)
                }
            })
            .on_drag_move::<RowSwipe>(cx.listener(
                move |this, ev: &gpui::DragMoveEvent<RowSwipe>, _, cx| {
                    let dragged = ev.drag(cx).id;
                    this.swipe_row(dragged, ev.event.position.x, cx);
                },
            ))
            .on_drag_move::<DraggedItem>(cx.listener(
                move |this, ev: &gpui::DragMoveEvent<DraggedItem>, _, cx| {
                    let after = f32::from(ev.event.position.y)
                        > f32::from(ev.bounds.origin.y) + f32::from(ev.bounds.size.height) / 2.0;
                    this.drag_over_row(id, after, cx);
                },
            ))
            .drag_over::<DraggedItem>(|s, _, _, _| s.border_color(rgb(th::CYAN)))
            .on_drop(cx.listener(move |this, dragged: &DraggedItem, _, cx| {
                this.end_drag(cx);
                this.move_item(dragged.id, id, cx)
            }))
            // Remembers this card's laid-out height for its eventual collapse.
            .child(motion::measure_row(id))
            // header row
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .id(SharedString::from(format!("grip-{id}")))
                            .flex_none()
                            .p_1()
                            .cursor_grab()
                            .tooltip(tip("Drag to reorder"))
                            .on_drag(
                                DraggedItem {
                                    id,
                                    label: drag_label,
                                },
                                {
                                    let weak = weak.clone();
                                    move |d, _, _, cx| {
                                        let _ = weak.update(cx, |this, cx| this.begin_drag(id, cx));
                                        cx.new(|_| DragPreview {
                                            label: d.label.clone(),
                                        })
                                    }
                                },
                            )
                            .child(icon("icons/grip.svg", 14., th::faint())),
                    )
                    .child(icon_tile(tile_icon, accent, 40.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id(SharedString::from(format!("name-{id}")))
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .whitespace_nowrap()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tooltip(tip(item.path.display().to_string()))
                                    .child(SharedString::from(file_name)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(th::muted())
                                    .child(SharedString::from(meta.join(" · "))),
                            ),
                    )
                    .children(tags)
                    .when(has_custom, |d| {
                        d.child(
                            tag(
                                SharedString::from(format!("custom-{id}")),
                                "custom",
                                th::VIOLET,
                            )
                            .tooltip(tip("This file has its own options")),
                        )
                    })
                    .when(relevant.any() && !in_flight, |d| {
                        d.child(
                            icon_button(
                                SharedString::from(format!("opt-{id}")),
                                "icons/settings.svg",
                                "Options for this file",
                            )
                            .when(item.options_open, |b| b.bg(th::wash_hi()))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.toggle_options(id, cx)),
                            ),
                        )
                    })
                    .when(!in_flight, |d| {
                        d.child(
                            icon_button(
                                SharedString::from(format!("rm-{id}")),
                                "icons/x.svg",
                                "Remove from the list",
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx))),
                        )
                    }),
            )
            // format picker: the picked targets, then the rest on demand
            .when(!item.targets.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when(chips_open, |d| d.child(section_label("CONVERT TO")))
                        // Collapsed: one line, the picked targets, the way out to
                        // the rest. Expanded: the groups, then the way back.
                        .when(!chips_open, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .items_center()
                                            .flex_wrap()
                                            .gap_2()
                                            .children(picked_chips)
                                            .when(item.selected.is_empty(), |d| {
                                                d.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(th::faint())
                                                        .child("No format picked yet"),
                                                )
                                            })
                                            .when(hidden > 0, |d| {
                                                d.child(self.chips_toggle(item, picked, cx))
                                            }),
                                    )
                                    .when_some(estimate, |d, text| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .text_xs()
                                                .text_color(th::faint())
                                                .child(text),
                                        )
                                    }),
                            )
                        })
                        .when(chips_open, |d| {
                            d.child(div().flex().flex_col().gap_2().children(group_rows))
                                .child(div().flex().child(self.chips_toggle(item, picked, cx)))
                        }),
                )
            })
            .children(options_panel)
            // progress: a hairline until there is a bar to show
            .child(if fraction <= 0.0 {
                div().h(px(1.)).w_full().bg(th::line()).into_any_element()
            } else {
                div()
                    .h(px(6.))
                    .w_full()
                    .rounded_full()
                    .bg(th::wash_hi())
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(fraction))
                            .rounded_full()
                            .when(done, |d| d.bg(th::good()))
                            .when(!done, |d| d.bg(th::brand(90.0))),
                    )
                    .into_any_element()
            })
            // status row
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(status_color)
                    .when_some(status_icon, |d, path| {
                        d.child(if path == "icons/check.svg" {
                            motion::drawn_check(&format!("check-{id}"), 14., th::good())
                        } else {
                            icon(path, 14., status_color).into_any_element()
                        })
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(status_el),
                    )
                    .when_some(size_delta, |d, (text, good)| {
                        d.child(
                            div()
                                .flex_none()
                                .text_color(if good { th::good() } else { th::warn() })
                                .child(SharedString::from(text)),
                        )
                    })
                    .children(actions),
            )
            .children(error_box);

        // Lift: the dragged card floats up a few pixels while its preview chip
        // follows the pointer and the list opens a gap at the drop target.
        let card = card.with_animation(
            SharedString::from(format!("lift-{id}-{lifted}")),
            Animation::new(std::time::Duration::from_millis(140))
                .with_easing(motion::ease_out_cubic),
            move |el, d| el.top(px(if lifted { -3.0 * d } else { 0.0 })),
        );

        // Swipe: behind the sliding card, the delete action stretches in from
        // zero width to exactly as far as the row has moved.
        let outer = div()
            .relative()
            .w_full()
            .rounded_xl()
            .when(swipe_offset > 0.0, |d| d.overflow_hidden())
            .when(swipe_offset > 0.0, |d| {
                let strong = swipe_offset >= SWIPE_COMMIT;
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .bottom_0()
                        .w(px(swipe_offset))
                        .bg(th::with_alpha(
                            th::t().bad,
                            if strong { 0x66 } else { 0x30 },
                        ))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .child(icon("icons/x.svg", 15., rgb(0xffffff)))
                        .when(swipe_offset > 46.0, |d| {
                            d.child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .child("Remove"),
                            )
                        }),
                )
            })
            .child(card);
        outer.into_any_element()
    }

    /// Per-file options: only the controls that matter for this file's target.
    fn render_item_options(
        &self,
        item: &Item,
        rel: &Relevant,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item.id;
        let o = item.opts.clone().unwrap_or_else(|| self.settings.options());

        fn row(label: &'static str, control: impl IntoElement) -> gpui::Div {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(th::muted())
                        .child(label),
                )
                .child(div().flex_none().child(control))
        }

        let mut rows: Vec<AnyElement> = Vec::new();
        if rel.quality {
            let group = seg_group(
                [("Good", 75u8), ("High", 90), ("Maximum", 100)]
                    .into_iter()
                    .map(|(label, v)| {
                        seg_button(
                            SharedString::from(format!("iq-{id}-{v}")),
                            label,
                            o.image_quality == v,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tweak_item(id, cx, |o| o.image_quality = v)
                        }))
                    })
                    .collect(),
            );
            rows.push(row("Quality", group).into_any_element());
        }
        if rel.size {
            let group = seg_group(
                [
                    ("Original", None),
                    ("3840", Some(3840u32)),
                    ("1920", Some(1920)),
                    ("1280", Some(1280)),
                ]
                .into_iter()
                .map(|(label, v)| {
                    seg_button(
                        SharedString::from(format!("is-{id}-{}", v.unwrap_or(0))),
                        label,
                        o.image_max_dimension == v,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tweak_item(id, cx, |o| o.image_max_dimension = v)
                    }))
                })
                .collect(),
            );
            rows.push(row("Largest size (px)", group).into_any_element());
        }
        if rel.bitrate {
            let group = seg_group(
                [128u32, 192, 256, 320]
                    .into_iter()
                    .map(|v| {
                        seg_button(
                            SharedString::from(format!("ib-{id}-{v}")),
                            format!("{v}"),
                            o.audio_bitrate_kbps == v,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tweak_item(id, cx, |o| o.audio_bitrate_kbps = v)
                        }))
                    })
                    .collect(),
            );
            rows.push(row("Audio bitrate (kbps)", group).into_any_element());
        }
        if rel.crf {
            let group = seg_group(
                [("Best", 18u8), ("Balanced", 23), ("Small", 28)]
                    .into_iter()
                    .map(|(label, v)| {
                        seg_button(
                            SharedString::from(format!("ic-{id}-{v}")),
                            label,
                            o.video_crf == v,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tweak_item(id, cx, |o| o.video_crf = v)
                        }))
                    })
                    .collect(),
            );
            rows.push(row("Video quality", group).into_any_element());
        }
        if rel.page {
            let page = o.pdf_page.max(1);
            let stepper = div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    text_button(
                        SharedString::from(format!("pg-dec-{id}")),
                        "−",
                        None,
                        "Previous page",
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tweak_item(id, cx, |o| {
                            o.pdf_page = o.pdf_page.saturating_sub(1).max(1)
                        })
                    })),
                )
                .child(
                    div()
                        .min_w(px(44.))
                        .flex()
                        .justify_center()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("{page}")),
                )
                .child(
                    text_button(
                        SharedString::from(format!("pg-inc-{id}")),
                        "+",
                        None,
                        "Next page",
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tweak_item(id, cx, |o| o.pdf_page += 1)
                    })),
                );
            rows.push(row("PDF page", stepper).into_any_element());
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(th::wash())
            .border_1()
            .border_color(th::line())
            .children(rows)
            .when(item.opts.is_some(), |d| {
                d.child(
                    div().flex().child(
                        text_button(
                            SharedString::from(format!("io-reset-{id}")),
                            "Use default options",
                            Some("icons/retry.svg"),
                            "Go back to the options from Settings",
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.reset_item_options(id, cx)),
                        ),
                    ),
                )
            })
            .into_any_element()
    }

    // ───────────────────────── footer ─────────────────────────

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let total = self.items.len();
        let convertible = self.convertible();
        let can_convert = !self.busy && convertible > 0;
        let k = mod_key();

        let left: AnyElement = if self.busy {
            let (finished, batch_total, fraction) = self.batch_progress();
            let pct = (fraction * 100.0).clamp(0.0, 100.0) as u32;
            let eta = self
                .eta()
                .map(|d| format!(" · ~{} left", short_duration(d)))
                .unwrap_or_default();
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .text_sm()
                        .text_color(th::muted())
                        .child(motion::odometer(
                            "foot-done",
                            &finished.to_string(),
                            14.0,
                            th::muted(),
                        ))
                        .child(SharedString::from(format!(" of {batch_total} done · ")))
                        .child(motion::odometer(
                            "foot-pct",
                            &format!("{pct}%"),
                            14.0,
                            th::muted(),
                        ))
                        .when(!eta.is_empty(), |d| d.child(SharedString::from(eta))),
                )
                .child(
                    div()
                        .w(px(160.))
                        .h(px(6.))
                        .rounded_full()
                        .bg(th::wash_hi())
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(fraction))
                                .rounded_full()
                                .bg(th::brand(90.0)),
                        ),
                )
                .into_any_element()
        } else if let Some((text, ok)) = &self.summary {
            // The batch's closing line decodes in once, so "converted" visibly
            // resolves instead of appearing as a finished sentence.
            let shown = motion::decode("summary", text);
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .text_color(if *ok { th::good() } else { th::warn() })
                .child(if *ok {
                    motion::drawn_check("summary-check", 15., th::good())
                } else {
                    icon("icons/alert.svg", 15., th::warn()).into_any_element()
                })
                .child(SharedString::from(shown))
                .into_any_element()
        } else {
            div()
                .text_sm()
                .text_color(th::muted())
                .child(if self.visible.len() == total {
                    format!("{total} file{}", if total == 1 { "" } else { "s" })
                } else {
                    format!("{} of {total} files", self.visible.len())
                })
                .into_any_element()
        };

        let clear = ghost_button("clear", "Clear finished", "icons/broom.svg")
            .tooltip(tip(format!("Remove finished and cancelled files  ({k}K)")))
            .when(!self.has_finished(), |b| b.opacity(0.4))
            .when(self.has_finished(), |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.clear_finished(cx)))
            });

        // What to do next with the result: both only matter once a batch has run.
        let failed_count = self
            .items
            .iter()
            .filter(|i| matches!(i.state, State::Failed(_)))
            .count();
        let open_folder = (!self.busy && self.summary.is_some())
            .then(|| {
                ghost_button("open-folder", "Open folder", "icons/folder.svg")
                    .tooltip(tip("Show the converted files in Explorer"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_output_folder(cx)))
            })
            .filter(|_| {
                !matches!(self.settings.output, OutputMode::NextToSource) || self.has_finished()
            });
        let retry = (failed_count > 0 && !self.busy).then(|| {
            text_button(
                SharedString::from("retry-failed"),
                format!("Retry {failed_count} failed"),
                Some("icons/retry.svg"),
                "Convert the files that failed again",
            )
            .text_color(th::warn())
            .on_click(cx.listener(|this, _, _, cx| this.retry_failed(cx)))
        });

        let main_button: AnyElement = if self.busy {
            danger_button("cancel-all", "Cancel all", "icons/stop.svg")
                .tooltip(tip(format!("Stop every running and queued file  ({k}.)")))
                .on_click(cx.listener(|this, _, _, cx| this.cancel_all(cx)))
                .into_any_element()
        } else {
            let label = match self.multi.len() {
                0 if convertible > 1 => format!("Convert all ({convertible})"),
                0 => "Convert".to_string(),
                n => format!("Convert {n} picked"),
            };
            primary_button("convert", label, "icons/play.svg")
                .tooltip(tip(format!("Start converting  ({k}Enter)")))
                .when(!can_convert, |b| b.opacity(0.4))
                .when(can_convert, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.start(None, cx)))
                })
                .into_any_element()
        };

        // The buttons never move or clip: the line on the left gives way first.
        div()
            .flex()
            .items_center()
            .gap_2()
            // The padded column and this row disagree about where the right
            // edge is; asking for it back keeps the primary button off the frame.
            .pr(px(24.))
            .child(div().flex_1().min_w_0().overflow_hidden().child(left))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(retry)
                    .children(open_folder)
                    .child(clear)
                    .child(main_button),
            )
    }

    /// Notices as a pile: the newest is in front, older ones peek from behind
    /// it, and hovering the pile spreads them out to be read.
    fn render_toasts(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut list: Vec<(String, u64, bool, bool)> = Vec::new();
        for n in &self.notice_stack {
            list.push((n.msg.clone(), n.seq, n.undo, false));
        }
        if let Some(n) = &self.notice {
            list.push((n.msg.clone(), n.seq, n.undo, true));
        }
        if list.is_empty() {
            return None;
        }
        let total = list.len();
        let open = self.toast_open;
        let mut children: Vec<AnyElement> = Vec::with_capacity(total);
        for (idx, (msg, seq, undo, newest)) in list.into_iter().enumerate() {
            let i = total - 1 - idx; // 0 = newest, 1 = one behind it
            let collapsed = 6.0 * i as f32;
            let expanded = 46.0 * i as f32;
            // Built where it is coming FROM; the animator moves to where it is
            // heading, so closing the pile animates back down too.
            let (from_y, to_y) = if open {
                (collapsed, expanded)
            } else {
                (expanded, collapsed)
            };
            let pill = div()
                .relative()
                .flex()
                .items_center()
                .gap_2()
                .pl(px(14.))
                .pr(px(if newest && undo { 6. } else { 14. }))
                .py(px(6.))
                .mx(px(if !newest && !open { 24. } else { 0. }))
                .rounded_full()
                .bg(th::raised())
                .border_1()
                .border_color(if newest {
                    th::with_alpha(th::VIOLET, 0x77)
                } else {
                    th::line()
                })
                .shadow_md()
                .text_sm()
                .when(newest, |p| p.shadow_lg())
                .child(SharedString::from(msg))
                .when(newest && undo, |p| {
                    p.child(
                        text_button(
                            "undo",
                            "Undo",
                            Some("icons/undo.svg"),
                            format!("Undo  ({}Z)", mod_key()),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.undo(cx))),
                    )
                });
            let entered = pill.with_animation(
                SharedString::from(format!("toast-in-{seq}")),
                Animation::new(std::time::Duration::from_millis(200))
                    .with_easing(motion::ease_out_cubic),
                move |el, d| el.opacity(d).top(px((1.0 - d) * 10.0)),
            );
            children.push(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(from_y))
                    .flex()
                    .justify_center()
                    .child(entered)
                    .with_animation(
                        SharedString::from(format!("toast-{seq}-{i}-{open}")),
                        Animation::new(std::time::Duration::from_millis(190))
                            .with_easing(motion::ease_out_cubic),
                        move |el, d| el.bottom(px(from_y + (to_y - from_y) * d)),
                    )
                    .into_any_element(),
            );
        }
        let pile = div()
            .id("toast-pile")
            .occlude()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(84.))
            .h(px(if open { 168. } else { 54. }))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if this.toast_open != *hovered {
                    this.toast_open = *hovered;
                    cx.notify();
                }
            }))
            .children(children);
        Some(pile.into_any_element())
    }

    // ───────────────────────── shortcuts sheet ─────────────────────────

    /// F1 / "?": every key the app listens to, in one place. The legend used to
    /// live only in the empty state, so it vanished the moment a file arrived.
    fn render_help(&self, cx: &mut Context<Self>) -> AnyElement {
        let k = mod_key();
        let rows: Vec<(String, &'static str)> = vec![
            (format!("{k}O"), "Add files"),
            ("Enter".into(), "Convert the picked file"),
            (format!("{k}Enter"), "Convert everything shown"),
            ("↑ ↓".into(), "Move through the queue"),
            (
                "Space".to_string(),
                "Options for the picked file, or the format under the cursor",
            ),
            (
                "← →".to_string(),
                "Move along the format chips while a row is open",
            ),
            ("Del".into(), "Remove the picked file"),
            (format!("{k}Z"), "Undo the last removal or \"set all\""),
            (format!("{k}K"), "Clear finished files"),
            (format!("{k},"), "Settings"),
            (format!("{k}."), "Cancel everything"),
            (format!("{k}Shift+C"), "Copy every error"),
            ("F1".into(), "This sheet"),
            ("Esc".into(), "Close a panel"),
            ("Tab".into(), "Move between controls"),
            ("/".into(), "Search file names and folders"),
            ("Shift+click".into(), "Pick a range of rows"),
            ("Shift+↑ ↓".into(), "Grow or shrink the range"),
        ];
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .map(|(keys, what)| {
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div().flex_none().min_w(px(96.)).flex().justify_end().child(
                            div()
                                .px(px(7.))
                                .py(px(2.))
                                .rounded_md()
                                .bg(th::wash())
                                .border_1()
                                .border_color(th::line())
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(th::muted())
                                .child(SharedString::from(keys)),
                        ),
                    )
                    .child(div().text_sm().text_color(th::muted()).child(what))
                    .into_any_element()
            })
            .collect();

        div()
            .id("help-overlay")
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            // A dimmed backdrop: the sheet is a mode, and the queue behind it
            // should not read as still usable.
            .bg(th::with_alpha(th::t().ink, 0xb8))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.toggle_help(cx)),
            )
            .child(
                div()
                    .w(px(460.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p(px(22.))
                    .rounded_xl()
                    .bg(th::raised())
                    .border_1()
                    .border_color(th::line())
                    .shadow_lg()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .child("Keyboard shortcuts"),
                            )
                            .child(
                                icon_button("help-close", "icons/x.svg", "Close  (Esc)")
                                    .on_click(cx.listener(|this, _, _, cx| this.toggle_help(cx))),
                            ),
                    )
                    .child(div().flex().flex_col().gap_2().children(rows))
                    .child(
                        div()
                            .text_xs()
                            .text_color(th::faint())
                            .child("Drag files or folders anywhere on the window to add them."),
                    ),
            )
            .into_any_element()
    }

    // ───────────────────────── settings panel ─────────────────────────

    fn render_settings(&self, _window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;

        // Short controls sit next to their label; long ones go underneath.
        fn inline(label: &'static str, control: impl IntoElement) -> gpui::Div {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(label))
                .child(div().flex_none().child(control))
        }
        fn stacked(label: &'static str, control: impl IntoElement) -> gpui::Div {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(label))
                .child(control)
        }
        fn heading(text: &'static str) -> gpui::Div {
            div().pt(px(6.)).child(section_label(text))
        }

        let theme = seg_group(vec![
            seg_button("theme-auto".into(), "Auto", s.theme == ThemeChoice::Auto).on_click(
                cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.theme = ThemeChoice::Auto)),
            ),
            seg_button("theme-dark".into(), "Dark", s.theme == ThemeChoice::Dark).on_click(
                cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.theme = ThemeChoice::Dark)),
            ),
            seg_button("theme-light".into(), "Light", s.theme == ThemeChoice::Light).on_click(
                cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.theme = ThemeChoice::Light)),
            ),
        ]);
        let notify = seg_group(vec![
            seg_button("nt-on".into(), "On", s.notify)
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.notify = true))),
            seg_button("nt-off".into(), "Off", !s.notify)
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.notify = false))),
        ]);

        let folder_label = match &s.output {
            OutputMode::Folder(p) => Some(p.display().to_string()),
            OutputMode::NextToSource => None,
        };
        let output = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(seg_group(vec![
                seg_button(
                    "out-next".into(),
                    "Next to original",
                    folder_label.is_none(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tweak(cx, |s| s.output = OutputMode::NextToSource)
                })),
                seg_button(
                    "out-folder".into(),
                    "Choose folder…",
                    folder_label.is_some(),
                )
                .on_click(cx.listener(|this, _, _, cx| this.choose_output_folder(cx))),
            ]))
            .when_some(folder_label, |d, path| {
                d.child(
                    div()
                        .id("out-path")
                        .text_xs()
                        .text_color(th::muted())
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .tooltip(tip(path.clone()))
                        .child(SharedString::from(path)),
                )
            });
        let conflict = seg_group(vec![
            seg_button("ow-rename".into(), "Keep both", !s.overwrite)
                .tooltip(tip("Adds “-converted” to the name, e.g. photo-converted.jpg"))
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.overwrite = false))),
            seg_button("ow-over".into(), "Overwrite", s.overwrite)
                .tooltip(tip("Replaces an existing file with the same name. The original input file is never overwritten."))
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.overwrite = true))),
        ]);

        let quality = seg_group(
            [("Good", 75u8), ("High", 90), ("Maximum", 100)]
                .into_iter()
                .map(|(label, v)| {
                    seg_button(
                        SharedString::from(format!("q-{v}")),
                        label,
                        s.image_quality == v,
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.tweak(cx, |s| s.image_quality = v)),
                    )
                })
                .collect(),
        );
        let max_size =
            seg_group(
                [
                    ("Original", None),
                    ("3840 px", Some(3840u32)),
                    ("1920 px", Some(1920)),
                    ("1280 px", Some(1280)),
                ]
                .into_iter()
                .map(|(label, v)| {
                    seg_button(
                        SharedString::from(format!("ms-{}", v.unwrap_or(0))),
                        label,
                        s.image_max_dimension == v,
                    )
                    .tooltip(tip(
                        "Larger images are scaled down to fit; smaller ones are never enlarged.",
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tweak(cx, |s| s.image_max_dimension = v)
                    }))
                })
                .collect(),
            );
        let bitrate = seg_group(
            [128u32, 192, 256, 320]
                .into_iter()
                .map(|v| {
                    seg_button(
                        SharedString::from(format!("br-{v}")),
                        format!("{v} kbps"),
                        s.audio_bitrate_kbps == v,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tweak(cx, |s| s.audio_bitrate_kbps = v)
                    }))
                })
                .collect(),
        );
        let video = seg_group(
            [("Best", 18u8), ("Balanced", 23), ("Small file", 28)]
                .into_iter()
                .map(|(label, v)| {
                    seg_button(
                        SharedString::from(format!("crf-{v}")),
                        label,
                        s.video_crf == v,
                    )
                    .tooltip(tip(
                        "Higher quality means bigger files and slower conversions.",
                    ))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.tweak(cx, |s| s.video_crf = v)),
                    )
                })
                .collect(),
        );

        // Preset chips: one click sets quality, size, bitrate and CRF together.
        let mut preset_chips: Vec<AnyElement> = Vec::new();
        let builtin_names: Vec<String> = crate::settings::builtin_presets()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        for p in self.presets() {
            let name = p.name.clone();
            let active = p.matches(s);
            let label = format!("{} · {}", p.name, p.describe());
            preset_chips.push(
                seg_button(SharedString::from(format!("preset-{name}")), label, active)
                    .tooltip(tip(format!(
                        "Quality {}, {} px{}",
                        p.image_quality,
                        p.image_max_dimension
                            .map(|d| d.to_string())
                            .unwrap_or_else(|| "original".into()),
                        if builtin_names.contains(&p.name) {
                            ""
                        } else {
                            " (saved by you)"
                        }
                    )))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.apply_preset(name.clone(), cx)),
                    )
                    .into_any_element(),
            );
        }
        let user_presets: Vec<AnyElement> = s
            .presets
            .iter()
            .map(|p| {
                let name = p.name.clone();
                let shown = name.clone();
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(tag(
                        SharedString::from(format!("keep-{name}")),
                        shown,
                        th::VIOLET,
                    ))
                    .child(
                        icon_button(
                            SharedString::from(format!("del-preset-{name}")),
                            "icons/x.svg",
                            "Delete this preset",
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.remove_preset(name.clone(), cx)),
                        ),
                    )
                    .into_any_element()
            })
            .collect();
        let save_preset = ghost_button("save-preset", "Save current as preset", "icons/plus.svg")
            .tooltip(tip(
                "Remembers the quality, size, bitrate and video settings below",
            ))
            .on_click(cx.listener(|this, _, _, cx| this.save_preset(cx)));
        let presets_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().flex_wrap().gap_2().children(preset_chips))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(save_preset)
                    .children(user_presets),
            );

        let metadata = seg_group(vec![
            seg_button("md-on".into(), "Keep", s.keep_metadata)
                .tooltip(tip("Copies the colour profile and EXIF (camera, date, orientation) into the converted image"))
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.keep_metadata = true))),
            seg_button("md-off".into(), "Drop", !s.keep_metadata)
                .tooltip(tip("Writes a plain image with no metadata"))
                .on_click(cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.keep_metadata = false))),
        ]);
        let recycle = seg_group(vec![
            seg_button("rc-on".into(), "Recycle Bin", s.recycle_replaced)
                .tooltip(tip(
                    "The file being replaced goes to the Recycle Bin, so it can be restored",
                ))
                .on_click(
                    cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.recycle_replaced = true)),
                ),
            seg_button("rc-off".into(), "Delete", !s.recycle_replaced)
                .tooltip(tip("The file being replaced is deleted outright"))
                .on_click(
                    cx.listener(|this, _, _, cx| this.tweak(cx, |s| s.recycle_replaced = false)),
                ),
        ]);

        // Watch folder: one folder, on or off. Files that land in it are queued
        // and converted the way a dropped file would be, so there is no second set
        // of targets to choose here.
        let watching = self.watch.as_ref().map(|w| w.dir.clone());
        let watch_ctl =
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(seg_group(vec![
                    seg_button("watch-off".into(), "Off", watching.is_none())
                        .on_click(cx.listener(|this, _, _, cx| this.stop_watch(cx))),
                    seg_button("watch-on".into(), "Choose folder…", watching.is_some())
                        .on_click(cx.listener(|this, _, _, cx| this.choose_watch_folder(cx))),
                ]))
                .when_some(watching, |d, dir| {
                    let shown = dir.display().to_string();
                    d.child(
                        div()
                            .id("watch-path")
                            .text_xs()
                            .text_color(gpui::rgb(th::CYAN))
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .tooltip(tip(shown.clone()))
                            .child(SharedString::from(format!("● watching {shown}"))),
                    )
                })
                .child(div().text_xs().text_color(th::faint()).child(
                    "Files that land in this folder are added and converted as they arrive.",
                ));

        let thumb = Self::scroll_thumb(&self.settings_scroll);

        // A sheet, not a popover: full height at the right edge, so it reads as
        // part of the window instead of a card floating over the queue.
        div()
            .id("settings-panel")
            .occlude()
            .absolute()
            .top_0()
            .right_0()
            .h_full()
            .w(px(420.))
            .flex()
            .flex_col()
            .rounded_tl(px(18.))
            .rounded_bl(px(18.))
            .bg(th::raised())
            .border_1()
            .border_color(th::line())
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_settings(cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_4()
                    .pt_3()
                    .pb_2()
                    .child(
                        div()
                            .flex_1()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .child("Settings"),
                    )
                    .child(
                        icon_button("settings-close", "icons/x.svg", "Close  (Esc)")
                            .on_click(cx.listener(|this, _, _, cx| this.dismiss_settings(cx))),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("settings-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.settings_scroll)
                            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .pl_4()
                            .pr(px(20.))
                            .pb_4()
                            .child(heading("GENERAL"))
                            .child(inline("Theme", theme))
                            .child(inline("Notify when a long batch ends", notify))
                            .child(heading("OUTPUT"))
                            .child(stacked("Save converted files", output))
                            .child(inline("If the name already exists", conflict))
                            .child(inline("Replace by moving the old file to", recycle))
                            .child(heading("WATCH A FOLDER"))
                            .child(stacked("Convert files as they arrive", watch_ctl))
                            .child(heading("IMAGES"))
                            .child(stacked("Presets", presets_block))
                            .child(stacked("Quality (JPEG, WebP, AVIF)", quality))
                            .child(stacked("Largest image size", max_size))
                            .child(inline("Metadata", metadata))
                            .child(heading("AUDIO & VIDEO"))
                            .child(stacked("Audio bitrate (MP3, Ogg, Opus, AAC)", bitrate))
                            .child(inline("Video quality", video))
                            .child(
                                div().pt(px(6.)).flex().child(
                                    ghost_button("reset", "Reset to defaults", "icons/retry.svg")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.tweak(cx, |s| s.reset_preferences())
                                        })),
                                ),
                            ),
                    )
                    .when_some(thumb, |d, (top, height)| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(top))
                                .right(px(8.))
                                .w(px(4.))
                                .h(px(height))
                                .rounded_full()
                                .bg(th::with_alpha(th::t().muted, 0x70)),
                        )
                    }),
            )
    }
}

/// Rows built since the last frame. Set `UBERCONV_DEBUG_ROWS=1` to print it:
/// with the virtualised list this stays at a handful however long the queue is.
static ROWS_BUILT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// One header button of the theme switch. The tooltip names the choice so the
/// icon alone is never the only thing saying what it does.
fn theme_button(
    id: &'static str,
    path: &'static str,
    choice: ThemeChoice,
    current: ThemeChoice,
    cx: &mut Context<ConverterApp>,
) -> gpui::Stateful<gpui::Div> {
    let hint = match choice {
        ThemeChoice::Auto => "Theme: follow the system",
        ThemeChoice::Dark => "Theme: dark",
        ThemeChoice::Light => "Theme: light",
    };
    icon_button(id, path, hint)
        .size(px(24.))
        .when(current == choice, |b| b.bg(th::wash_hi()))
        .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            let origin = match ev {
                ClickEvent::Mouse(m) => m.down.position,
                ClickEvent::Keyboard(_) => this.theme_keyboard_origin(),
            };
            this.set_theme_at(choice, origin, cx)
        }))
}

/// Where the wipe starts when the theme is picked with the keyboard: the
/// middle of the switch, at the top of the window.
impl ConverterApp {
    pub fn theme_keyboard_origin(&self) -> Point<Pixels> {
        let (w, _) = self.last_size_public();
        Point { x: px(w / 2.0), y: px(36.0) }
    }
}

/// The family's icon as a stacked deck: at rest three tiles sit almost on top
/// of each other; on hover they fan out to either side.
fn fan_icon(fam: Family, color: u32, spread: bool) -> AnyElement {
    let mut tiles: Vec<AnyElement> = Vec::new();
    for k in [-1i32, 1, 0] {
        let (rest_x, rest_y, rest_a) = if k == 0 {
            (0.0, 0.0, 1.0)
        } else {
            (k as f32 * 2.0, 0.0, 0.72)
        };
        let (fan_x, fan_y, fan_a) = if k == 0 {
            (0.0, 0.0, 1.0)
        } else {
            (k as f32 * 15.0, 2.0, 0.92)
        };
        let (tx, ty, ta) = if spread {
            (fan_x, fan_y, fan_a)
        } else {
            (rest_x, rest_y, rest_a)
        };
        let tile = icon_tile(th::family_icon(fam), color, 30.)
            .relative()
            .left(px(rest_x))
            .top(px(rest_y))
            .opacity(rest_a);
        tiles.push(
            div()
                .absolute()
                .left_0()
                .top_0()
                .child(tile.with_animation(
                    SharedString::from(format!("fan-{}-{k}-{spread}", fam.name())),
                    Animation::new(std::time::Duration::from_millis(230))
                        .with_easing(motion::ease_out_cubic),
                    move |el, d| {
                        el.left(px(rest_x + (tx - rest_x) * d))
                            .top(px(rest_y + (ty - rest_y) * d))
                            .opacity(rest_a + (ta - rest_a) * d)
                    },
                ))
                .into_any_element(),
        );
    }
    div()
        .relative()
        .flex_none()
        .size(px(34.))
        .children(tiles)
        .into_any_element()
}

fn short_duration(d: std::time::Duration) -> String {
    let secs = d.as_secs();
    if secs < 90 {
        format!("{} s", secs.max(1))
    } else {
        format!("{} min", (secs + 30) / 60)
    }
}

impl Render for ConverterApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let want: SharedString = self.window_title().into();
        if want != self.title {
            window.set_window_title(&want);
            self.title = want;
        }

        // Theme: follow the system unless the user picked one.
        let light = match self.settings.theme {
            ThemeChoice::Light => true,
            ThemeChoice::Dark => false,
            ThemeChoice::Auto => matches!(
                window.appearance(),
                WindowAppearance::Light | WindowAppearance::VibrantLight
            ),
        };
        th::set_light(light);
        let size = window.viewport_size();
        self.track_window(f32::from(size.width), f32::from(size.height));
        // Keep the native handle so a finished batch can flash the taskbar.
        files::remember_window(window);

        // A drag that ended anywhere drops its lift and swipes; a decode still
        // running asks for the next frame.
        if self.dragging.is_some() && !cx.has_active_drag() {
            self.end_drag(cx);
        }
        if self.swipe.is_some() && !cx.has_active_drag() {
            self.end_swipe(cx);
        }
        if motion::any_decoding() {
            window.request_animation_frame();
        }
        if std::env::var_os("UBERCONV_DEBUG_ROWS").is_some() {
            let built = ROWS_BUILT.swap(0, std::sync::atomic::Ordering::Relaxed);
            eprintln!(
                "frame: {} items in queue, {built} rows built last frame",
                self.items.len()
            );
        }
        let has_items = !self.items.is_empty();
        let bulk = self.render_bulk_bar(cx);

        div()
            .size_full()
            .relative()
            .bg(th::ink())
            .text_color(th::text())
            .font_family(FONT_FAMILY)
            .key_context("ConverterApp")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenFiles, _, cx| this.open_dialog(cx)))
            .on_action(cx.listener(|this, _: &ConvertAll, _, cx| this.start(None, cx)))
            .on_action(cx.listener(|this, _: &CancelAll, _, cx| this.cancel_all(cx)))
            .on_action(cx.listener(|this, _: &ClearFinished, _, cx| this.clear_finished(cx)))
            .on_action(cx.listener(|this, _: &ToggleSettings, _, cx| this.toggle_settings(cx)))
            .on_action(cx.listener(|this, _: &CloseOverlay, _, cx| {
                if this.help_open {
                    this.toggle_help(cx)
                } else {
                    this.dismiss_settings(cx)
                }
            }))
            .on_action(cx.listener(|_, _: &NextField, window, _| window.focus_next()))
            .on_action(cx.listener(|_, _: &PrevField, window, _| window.focus_prev()))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .on_action(cx.listener(|this, _: &RemovePicked, _, cx| this.remove_picked(cx)))
            .on_action(
                cx.listener(|this, _: &TogglePickedOptions, _, cx| this.toggle_picked_options(cx)),
            )
            .on_action(cx.listener(|this, _: &CopyErrors, _, cx| this.copy_all_errors(cx)))
            .on_action(cx.listener(|this, _: &CombinePdf, _, cx| this.combine_into_pdf(cx)))
            .on_action(cx.listener(|this, _: &ConvertPicked, _, cx| this.convert_picked(cx)))
            .on_action(cx.listener(|this, _: &NextRow, _, cx| this.step_picked(1, false, cx)))
            .on_action(cx.listener(|this, _: &PrevRow, _, cx| this.step_picked(-1, false, cx)))
            .on_action(cx.listener(|this, _: &ChipNext, _, cx| this.step_chip(1, cx)))
            .on_action(cx.listener(|this, _: &ChipPrev, _, cx| this.step_chip(-1, cx)))
            .on_action(cx.listener(|this, _: &ExtendNextRow, _, cx| this.step_picked(1, true, cx)))
            .on_action(cx.listener(|this, _: &ExtendPrevRow, _, cx| this.step_picked(-1, true, cx)))
            .on_action(cx.listener(|this, _: &ToggleHelp, _, cx| this.toggle_help(cx)))
            .on_action(
                cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)),
            )
            // The whole window takes a drop, not just the strip at the top.
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(th::with_alpha(th::VIOLET, 0x1f)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.add_paths(paths.paths().to_vec(), cx);
            }))
            // soft violet glow at the top of the window
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(260.))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(th::glow(), 0.),
                        linear_color_stop(th::with_alpha(th::VIOLET, 0x00), 1.),
                    )),
            )
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p(px(24.))
                    .child(self.render_header(cx))
                    .child(self.render_drop_zone(has_items, cx))
                    .children(self.render_queue_bar(window, cx))
                    .children(bulk)
                    .when(!has_items, |d| d.child(self.render_capabilities(cx)))
                    .when(has_items, |d| {
                        d.child(self.render_queue(cx)).child(self.render_footer(cx))
                    }),
            )
            .when_some(self.render_toasts(cx), |d, pile| d.child(pile))
            .when_some(
                self.theme_wipe
                    .as_ref()
                    .filter(|w| w.old_light != th::t().light)
                    .map(|w| (w.old_light, w.started, w.origin)),
                |d, (old, started, origin)| {
                    d.child(motion::wipe_overlay(old, started, origin))
                },
            )
            .when(self.help_open, |d| d.child(self.render_help(cx)))
            .when(self.settings_open, |d| {
                d.child(self.render_settings(window, cx))
            })
    }
}
