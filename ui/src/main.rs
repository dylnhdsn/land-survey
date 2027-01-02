//! Native GPUI desktop shell for `land-survey`.
//!
//! Renders immutable snapshots prepared by `landsurvey-presenter` and never accesses SQLite or
//! math crates directly.

mod state;
mod theme;
mod views;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Application, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, size,
};

use crate::state::{AppState, Tab};

impl Render for AppState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.active_tab {
            Tab::Map => views::map_canvas::render_map(self, cx).into_any_element(),
            Tab::Desk => views::desk::render_desk(self).into_any_element(),
            Tab::Adjustments => views::adjustments::render_adjustments(self).into_any_element(),
            Tab::Gnss => views::gnss::render_gnss(self).into_any_element(),
            Tab::DataAudit => views::data_audit::render_data_audit(self).into_any_element(),
            Tab::Verification => views::verification::render_verification(self, cx).into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::bg_app())
            .text_color(theme::text_primary())
            .child(views::header::render_header(self, cx))
            .child(div().flex().flex_1().w_full().child(body))
            .child(
                div()
                    .px(px(14.0))
                    .py(px(5.0))
                    .bg(theme::bg_panel())
                    .border_t_1()
                    .border_color(theme::border())
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(self.status_line.clone()),
            )
    }
}

fn parse_project_arg() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--project" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

fn main() {
    let project_path = parse_project_arg();
    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
        let open_result = cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            move |_, cx| cx.new(|_| AppState::initial(project_path.clone())),
        );
        if let Err(err) = open_result {
            eprintln!("failed to open land-survey window: {err}");
        }
    });
}
