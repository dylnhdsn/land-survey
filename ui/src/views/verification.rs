//! Live Rattle formal-verification, sensor ratchets, and parity test panel.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

use crate::state::AppState;
use crate::theme;

pub fn render_verification(state: &AppState, cx: &mut Context<AppState>) -> impl IntoElement {
    let ver = &state.snapshot.verification;
    let status_col = if ver.rattle_connected { theme::ok() } else { theme::warn() };

    let mut theorems = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .child(
            div().text_sm().text_color(theme::text_primary()).child("Target Proven Theorems (AnTT / Rattle)"),
        );
    for t in &ver.theorems {
        theorems = theorems.child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .text_color(theme::accent())
                .child(t.clone()),
        );
    }

    let mut sensors = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .child(
            div()
                .text_sm()
                .text_color(theme::text_primary())
                .child("Skippy-Style Ratchet Sensors (sensors/held/*.json)"),
        );
    for s in &ver.sensors {
        let col = if s.current <= s.held { theme::ok() } else { theme::danger() };
        sensors = sensors.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .child(div().text_color(theme::text_primary()).child(s.name.clone()))
                .child(div().text_color(col).child(format!("{} found / {} held", s.current, s.held))),
        );
    }

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(12.0))
        .p(px(16.0))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(theme::bg_panel())
                .border_1()
                .border_color(theme::border())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(div().text_sm().text_color(status_col).child(if ver.rattle_connected {
                            "Verified Rattle binary connected"
                        } else {
                            "Awaiting compiled Rattle binary (WSL2 bootstrap in progress)"
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::text_muted())
                                .child(ver.last_parity_summary.clone()),
                        ),
                )
                .child(
                    div()
                        .id("btn-run-parity")
                        .px(px(12.0))
                        .py(px(6.0))
                        .rounded(px(4.0))
                        .bg(theme::accent())
                        .text_xs()
                        .text_color(theme::bg_app())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.run_parity_check();
                            cx.notify();
                        }))
                        .child("Run Parity Check"),
                ),
        )
        .child(theorems)
        .child(sensors)
}
