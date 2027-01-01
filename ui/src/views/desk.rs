//! Desk & Checks view: open questions, decisions, rule checks, and out-of-date chains.

use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::state::AppState;
use crate::theme;

pub fn render_desk(state: &AppState) -> impl IntoElement {
    let desk = &state.snapshot.desk;

    let mut q_panel = section("Open Questions (Licensed Decision Required)");
    for q in &desk.questions {
        q_panel = q_panel.child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::warn())
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(div().text_sm().text_color(theme::text_primary()).child(q.prompt.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme::text_muted())
                        .child(format!("Who may answer: {} · {}", q.who_may_answer, q.record)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme::accent())
                        .child(format!("Options: {}", q.options.join("  |  "))),
                ),
        );
    }

    let mut c_panel = section("Rule Checks");
    for chk in &desk.checks {
        let (col, tag) = theme::badge_color(chk.badge);
        c_panel = c_panel.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme::text_primary())
                                .child(format!("{} — {}", chk.rule_id, chk.subject)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::text_muted())
                                .child(format!("Measured: {}  |  Limit: {}", chk.measured, chk.limit)),
                        ),
                )
                .child(div().text_xs().text_color(col).child(tag)),
        );
    }

    let mut o_panel = section("Out-of-Date Records & Recorded Decisions");
    for o in &desk.out_of_date {
        o_panel = o_panel.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .text_color(theme::warn())
                .child(format!("{}  ←  {}", o.record, o.chain.join(" ← "))),
        );
    }
    for d in &desk.decisions {
        o_panel = o_panel.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .flex()
                .flex_col()
                .child(div().text_sm().text_color(theme::ok()).child(format!("{}: {}", d.question, d.choice)))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme::text_muted())
                        .child(format!("{} — {}", d.person, d.reason)),
                ),
        );
    }

    div().flex().flex_col().flex_1().gap(px(12.0)).p(px(16.0)).child(q_panel).child(c_panel).child(o_panel)
}

fn section(title: &str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .child(div().text_sm().text_color(theme::text_primary()).child(title.to_owned()))
}
