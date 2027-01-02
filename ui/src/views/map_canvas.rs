//! Interactive 2D survey plot using GPUI `canvas()` + `PathBuilder`.

use gpui::{
    Bounds, Context, Hsla, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, PathBuilder, Pixels, ScrollWheelEvent, StatefulInteractiveElement, Styled,
    canvas, div, point, px,
};
use landsurvey_presenter::{LineSource, MapBounds, MapSnapshot, PlotPoint};

use crate::state::AppState;
use crate::theme;

struct Transform {
    min_e: f64,
    min_n: f64,
    scale: f64,
    ox: f32,
    oy: f32,
    h: f32,
}

impl Transform {
    fn fit(world: MapBounds, bounds: Bounds<Pixels>, pan_x: f32, pan_y: f32, zoom: f32) -> Self {
        let pad = 48.0_f32;
        let w = (f32::from(bounds.size.width) - 2.0 * pad).max(40.0);
        let h = (f32::from(bounds.size.height) - 2.0 * pad).max(40.0);
        let span_e = (world.max_e - world.min_e).max(1.0);
        let span_n = (world.max_n - world.min_n).max(1.0);
        let base_scale = (f64::from(w) / span_e).min(f64::from(h) / span_n);
        let scale = base_scale * f64::from(zoom.clamp(0.1, 40.0));
        let draw_w = (span_e * scale) as f32;
        let draw_h = (span_n * scale) as f32;
        let ox = f32::from(bounds.origin.x) + (f32::from(bounds.size.width) - draw_w) * 0.5 + pan_x;
        let oy = f32::from(bounds.origin.y) + (f32::from(bounds.size.height) - draw_h) * 0.5 + pan_y;
        Self { min_e: world.min_e, min_n: world.min_n, scale, ox, oy, h: draw_h }
    }

    fn map(&self, e: f64, n: f64) -> gpui::Point<Pixels> {
        let x = self.ox + ((e - self.min_e) * self.scale) as f32;
        let y = self.oy + self.h - ((n - self.min_n) * self.scale) as f32;
        point(px(x), px(y))
    }
}

pub fn render_map(state: &AppState, cx: &mut Context<AppState>) -> impl IntoElement {
    let map: MapSnapshot = state.snapshot.map.clone();
    let vp = state.viewport;
    let selected = state.selected_point.clone();

    let plot = div()
        .id("survey-canvas-wrap")
        .flex_1()
        .h_full()
        .bg(theme::bg_canvas())
        .border_1()
        .border_color(theme::border())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                this.viewport.dragging = true;
                this.viewport.last_drag = Some((f32::from(ev.position.x), f32::from(ev.position.y)));
                cx.notify();
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                this.viewport.dragging = false;
                this.viewport.last_drag = None;
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
            if this.viewport.dragging {
                let cur = (f32::from(ev.position.x), f32::from(ev.position.y));
                if let Some((lx, ly)) = this.viewport.last_drag {
                    this.viewport.pan_x += cur.0 - lx;
                    this.viewport.pan_y += cur.1 - ly;
                }
                this.viewport.last_drag = Some(cur);
                cx.notify();
            }
        }))
        .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
            let delta = f32::from(ev.delta.pixel_delta(px(16.0)).y);
            let factor = if delta > 0.0 { 1.12 } else { 0.89 };
            this.viewport.zoom = (this.viewport.zoom * factor).clamp(0.15, 30.0);
            cx.notify();
        }))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |_, bounds, window, _| {
                    let xf = Transform::fit(map.bounds, bounds, vp.pan_x, vp.pan_y, vp.zoom);
                    // Background grid
                    for step in 0..=8 {
                        let frac = f64::from(step) / 8.0;
                        let e = map.bounds.min_e + frac * (map.bounds.max_e - map.bounds.min_e);
                        let n = map.bounds.min_n + frac * (map.bounds.max_n - map.bounds.min_n);
                        draw_seg(
                            window,
                            xf.map(e, map.bounds.min_n),
                            xf.map(e, map.bounds.max_n),
                            theme::grid_line(),
                            1.0,
                        );
                        draw_seg(
                            window,
                            xf.map(map.bounds.min_e, n),
                            xf.map(map.bounds.max_e, n),
                            theme::grid_line(),
                            1.0,
                        );
                    }
                    // Parcel fills
                    for parcel in &map.parcels {
                        if parcel.vertices.len() >= 3 {
                            let mut pb = PathBuilder::fill();
                            if let Some(first) = parcel.vertices.first() {
                                pb.move_to(xf.map(first[0], first[1]));
                                for v in parcel.vertices.iter().skip(1) {
                                    pb.line_to(xf.map(v[0], v[1]));
                                }
                                pb.close();
                                if let Ok(path) = pb.build() {
                                    let mut fill = theme::line_color(parcel.source);
                                    fill.a = 0.14;
                                    window.paint_path(path, fill);
                                }
                            }
                        }
                    }
                    // Lines (record / measured / decided)
                    for line in &map.lines {
                        let width = match line.source {
                            LineSource::Decided => 2.5,
                            LineSource::Measured => 2.0,
                            LineSource::Record => 1.5,
                        };
                        draw_seg(
                            window,
                            xf.map(line.from[0], line.from[1]),
                            xf.map(line.to[0], line.to[1]),
                            theme::line_color(line.source),
                            width,
                        );
                    }
                    // Points + 1-sigma error ellipses (scaled 400x for visibility)
                    for pt in &map.points {
                        let p = xf.map(pt.east_m, pt.north_m);
                        let col = theme::point_color(pt.role, pt.out_of_date);
                        if let Some([se, sn]) = pt.sigma_en_m {
                            let rx = (se * xf.scale * 400.0) as f32;
                            let ry = (sn * xf.scale * 400.0) as f32;
                            draw_rect_outline(window, p, rx.max(4.0), ry.max(4.0), col);
                        }
                        let r = if selected.as_deref() == Some(pt.record.as_str()) { 7.0 } else { 4.5 };
                        let mut pb = PathBuilder::fill();
                        pb.move_to(point(p.x - px(r), p.y - px(r)));
                        pb.line_to(point(p.x + px(r), p.y - px(r)));
                        pb.line_to(point(p.x + px(r), p.y + px(r)));
                        pb.line_to(point(p.x - px(r), p.y + px(r)));
                        pb.close();
                        if let Ok(path) = pb.build() {
                            window.paint_path(path, col);
                        }
                    }
                },
            )
            .size_full(),
        );

    let inspector = render_inspector(state, cx);
    div().flex().flex_row().flex_1().w_full().gap(px(12.0)).p(px(12.0)).child(plot).child(inspector)
}

fn draw_seg(
    window: &mut gpui::Window,
    a: gpui::Point<Pixels>,
    b: gpui::Point<Pixels>,
    color: Hsla,
    width: f32,
) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn draw_rect_outline(window: &mut gpui::Window, c: gpui::Point<Pixels>, rx: f32, ry: f32, mut color: Hsla) {
    color.a = 0.45;
    let mut pb = PathBuilder::stroke(px(1.0));
    pb.move_to(point(c.x - px(rx), c.y - px(ry)));
    pb.line_to(point(c.x + px(rx), c.y - px(ry)));
    pb.line_to(point(c.x + px(rx), c.y + px(ry)));
    pb.line_to(point(c.x - px(rx), c.y + px(ry)));
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn render_inspector(state: &AppState, cx: &mut Context<AppState>) -> impl IntoElement {
    let mut list = div()
        .w(px(300.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(12.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .rounded(px(6.0))
        .child(div().text_sm().text_color(theme::text_primary()).child("Parcels & Points"));

    for parcel in &state.snapshot.map.parcels {
        list = list.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(div().text_sm().text_color(theme::accent()).child(parcel.name.clone()))
                .child(div().text_xs().text_color(theme::text_primary()).child(parcel.area_label.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme::text_muted())
                        .child(format!("Closure: {}", parcel.misclosure_label)),
                ),
        );
    }

    for pt in &state.snapshot.map.points {
        list = list.child(point_row(pt, state.selected_point.as_deref() == Some(pt.record.as_str()), cx));
    }

    list = list.child(
        div()
            .id("btn-reset-view")
            .mt(px(4.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(4.0))
            .bg(theme::bg_card())
            .border_1()
            .border_color(theme::border())
            .text_xs()
            .text_color(theme::text_primary())
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.viewport = crate::state::Viewport::default();
                cx.notify();
            }))
            .child("Reset Pan / Zoom (drag & scroll)"),
    );
    list
}

fn point_row(pt: &PlotPoint, selected: bool, cx: &mut Context<AppState>) -> impl IntoElement {
    let rec = pt.record.clone();
    let col = theme::point_color(pt.role, pt.out_of_date);
    div()
        .id(gpui::SharedString::from(pt.record.clone()))
        .p(px(6.0))
        .rounded(px(4.0))
        .bg(if selected { theme::bg_app() } else { theme::bg_card() })
        .border_1()
        .border_color(if selected { theme::accent() } else { theme::border() })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.selected_point = Some(rec.clone());
            cx.notify();
        }))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .child(div().text_xs().text_color(col).child(pt.label.clone()))
                .child(div().text_xs().text_color(theme::text_muted()).child(if pt.out_of_date {
                    "OUT OF DATE".to_owned()
                } else {
                    pt.record.clone()
                })),
        )
        .child(div().text_xs().text_color(theme::text_muted()).child(pt.display_coords.clone()))
}
