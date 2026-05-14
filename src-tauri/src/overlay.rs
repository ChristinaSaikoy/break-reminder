use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn show_overlay(app_handle: &AppHandle) {
    if app_handle.get_webview_window("overlay").is_some() {
        return;
    }

    let _overlay = WebviewWindowBuilder::new(
        app_handle,
        "overlay",
        WebviewUrl::App("overlay.html".into()),
    )
    .title("")
    .fullscreen(true)
    .always_on_top(true)
    .decorations(false)
    .resizable(false)
    .skip_taskbar(true)
    .visible_on_all_workspaces(true)
    .build()
    .expect("failed to create overlay window");
}

pub fn dismiss_overlay(app_handle: &AppHandle) {
    if let Some(window) = app_handle.get_webview_window("overlay") {
        window.close().ok();
    }
}
