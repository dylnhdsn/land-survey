//! Top header bar and workspace tab navigation.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

use crate::state::{AppState, Tab};
use crate::theme;

pub fn render_header(state: &AppState, cx: &mut Context<AppState>) -> impl IntoElement {
    let hdr = &state.snapshot.header;
    let ver = &state.snapshot.verification;
    let ver_color = if ver.rattle_connected { theme::ok() } else { theme::warn() };
    let ver_text = if ver.rattle_connected {
        format!("Rattle Verified ({})", ver.binary_sha256.as_deref().unwrap_or("ok"))
    } else {
        "Oracle Mode (Rattle pending)".to_owned()
    };

    let mut tabs = div().flex().flex_row().gap(px(4.0)).px(px(12.0)).py(px(6.0));
    for tab in Tab::ALL {
        let active = state.active_tab == tab;
        let bg = if active { theme::bg_card() } else { theme::bg_panel() };
        let fg = if active { theme::accent() } else { theme::text_muted() };
        tabs = tabs.child(
            div()
                .id(tab.label())
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(bg)
                .border_1()
                .border_color(if active { theme::accent() } else { theme::border() })
                .text_sm()
                .text_color(fg)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.active_tab = tab;
                    cx.notify();
                }))
                .child(tab.label()),
        );
    }

    div()
        .flex()
        .flex_col()
        .bg(theme::bg_panel())
        .border_b_1()
        .border_color(theme::border())
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(16.0))
                .py(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(div().text_lg().text_color(theme::text_primary()).child(hdr.name.clone()))
                        .child(pill(format!("{} · {}", hdr.frame, hdr.epoch), theme::text_muted()))
                        .child(pill(
                            format!("{} · {}", hdr.display_unit.suffix(), hdr.ground_or_grid),
                            theme::accent(),
                        ))
                        .child(pill(
                            format!("{} actions · #{}", hdr.action_count, hdr.chain_hash_prefix),
                            theme::text_muted(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(pill(ver_text, ver_color))
                        .child(
                            div()
                                .id("btn-refresh-ver")
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(4.0))
                                .bg(theme::bg_card())
                                .border_1()
                                .border_color(theme::border())
                                .text_xs()
                                .text_color(theme::text_primary())
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_verification();
                                    cx.notify();
                                }))
                                .child("Probe Rattle"),
                        ),
                ),
        )
        .child(tabs)
}

fn pill(text: String, color: gpui::Hsla) -> impl IntoElement {
    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border())
        .text_xs()
        .text_color(color)
        .child(text)
}
