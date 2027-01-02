//! GNSS baselines and LAMBDA unimodularity status view.

use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::state::AppState;
use crate::theme;

pub fn render_gnss(state: &AppState) -> impl IntoElement {
    let mut wrap = div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(10.0))
        .p(px(16.0))
        .child(div().text_base().text_color(theme::text_primary()).child("GNSS Baseline Vectors"));

    for v in &state.snapshot.gnss.vectors {
        let badge_col = if v.unimodular_verified { theme::ok() } else { theme::warn() };
        let badge_txt = if v.unimodular_verified { "ZᵀY = I VERIFIED" } else { "UNVERIFIED" };
        wrap = wrap.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(theme::bg_panel())
                .border_1()
                .border_color(theme::border())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme::text_primary())
                                .child(format!("{} → {}  ({})", v.from, v.to, v.length_label)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::text_muted())
                                .child(format!("ΔXYZ {} · {} · {}", v.delta_label, v.frame, v.solution)),
                        ),
                )
                .child(div().text_xs().text_color(badge_col).child(badge_txt)),
        );
    }
    wrap
}
