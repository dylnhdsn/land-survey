//! Data & provenance audit view: hash-addressed files, action log, and kind counts.

use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::state::AppState;
use crate::theme;

pub fn render_data_audit(state: &AppState) -> impl IntoElement {
    let audit = &state.snapshot.data_audit;

    let mut files = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .child(div().text_sm().text_color(theme::text_primary()).child("Stored Files (SHA-256 Addressed)"));
    for f in &audit.files {
        files = files.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .child(div().text_color(theme::text_primary()).child(format!("{} ({})", f.name, f.kind)))
                .child(
                    div()
                        .text_color(theme::text_muted())
                        .child(format!("{} · #{}", f.size_label, f.sha256_prefix)),
                ),
        );
    }

    let mut actions = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border())
        .child(div().text_sm().text_color(theme::text_primary()).child("Append-Only Action Chain"));
    for a in &audit.actions {
        actions = actions.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .p(px(6.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .child(
                    div()
                        .text_color(theme::accent())
                        .child(format!("#{} {} ({})", a.number, a.command, a.actor)),
                )
                .child(
                    div().text_color(theme::text_muted()).child(format!("{} · {}", a.time, a.hash_prefix)),
                ),
        );
    }

    let mut counts = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(theme::bg_panel())
        .border_1()
        .border_color(theme::border());
    for (kind, records, things) in &audit.kind_counts {
        counts = counts.child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(4.0))
                .bg(theme::bg_card())
                .text_xs()
                .text_color(theme::text_primary())
                .child(format!("{kind}: {records} rec / {things} things")),
        );
    }

    div().flex().flex_col().flex_1().gap(px(12.0)).p(px(16.0)).child(counts).child(files).child(actions)
}
