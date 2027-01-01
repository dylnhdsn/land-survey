//! Least-squares adjustment runs and certified residual viewer.

use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::state::AppState;
use crate::theme;

pub fn render_adjustments(state: &AppState) -> impl IntoElement {
    let mut wrap = div().flex().flex_col().flex_1().gap(px(12.0)).p(px(16.0));
    for run in &state.snapshot.adjustments.runs {
        let cert = run
            .certified_residual_inf
            .map_or_else(|| "uncertified".to_owned(), |v| format!("||Nx−u||∞ = {v:.2e}"));
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(14.0))
            .rounded(px(6.0))
            .bg(theme::bg_panel())
            .border_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .text_color(theme::text_primary())
                            .child(format!("{} — {}", run.record, run.model)),
                    )
                    .child(div().text_xs().text_color(theme::ok()).child(run.global_test.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(format!("Variance factor s₀²: {:.3}", run.variance_factor))
                    .child(format!("Redundancy (n−u): {}", run.redundancy))
                    .child(div().text_color(theme::accent()).child(cert)),
            );

        for (label, res, rnum, tval, flagged) in &run.residuals {
            let color = if *flagged { theme::danger() } else { theme::text_primary() };
            card = card.child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .p(px(6.0))
                    .rounded(px(4.0))
                    .bg(theme::bg_card())
                    .text_xs()
                    .child(div().text_color(color).child(label.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(16.0))
                            .text_color(theme::text_muted())
                            .child(format!("v = {res}"))
                            .child(format!("r = {rnum:.2}"))
                            .child(
                                div()
                                    .text_color(color)
                                    .child(format!("w = {tval:.2}{}", if *flagged { "  FLAG" } else { "" })),
                            ),
                    ),
            );
        }
        wrap = wrap.child(card);
    }
    wrap
}
