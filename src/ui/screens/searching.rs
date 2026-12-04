//! Searching screen (device discovery).

use crate::ui::scale::px;
use gpui::{Context, IntoElement, ParentElement, Styled, Window, div, prelude::*};

use super::common::spinner;
use crate::ui::{RootView, theme};

pub fn render(
    root: &mut RootView,
    _window: &mut Window,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let _ = root;
    let view = cx.entity();

    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .text_color(theme::muted())
        .child(spinner(theme::brand()))
        .child(
            div()
                .text_size(px(13.))
                .child("Searching for a Soundcore device…"),
        )
        .child(
            div()
                .text_size(px(11.))
                .opacity(0.7)
                .child("Connect it via Bluetooth and it'll appear here."),
        )
        .child(reconnect_button())
        .child(super::update_notice(root, &view))
}

/// This screen is what you see when the link has dropped, so it is the natural
/// place to offer the recovery rather than making the user find the tray.
///
/// The app only attaches to a link the OS has already established; after a
/// suspend/resume it can sit here indefinitely because nothing re-pages the
/// device. This asks BlueZ to bring the link back up.
fn reconnect_button() -> impl IntoElement {
    div()
        .id("searching-reconnect")
        .mt_2()
        .px_3()
        .py(px(6.))
        .rounded_md()
        .border_1()
        .border_color(theme::border_medium())
        .text_size(px(11.))
        .text_color(theme::foreground())
        .hover(|st| st.bg(theme::hover_medium()))
        .cursor_pointer()
        .on_click(|_, _, _| {
            let _ = crate::state()
                .worker
                .tx
                .send(crate::services::worker::Command::Reconnect);
        })
        .child("Reconnect")
}
