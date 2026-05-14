use std::sync::{Arc, Mutex};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};

use crate::config::{save_config, AppConfig};
use crate::overlay::show_overlay;
use crate::timer::TimerState;

pub fn build_tray(app_handle: &AppHandle) -> tauri::Result<()> {
    let settings_item = MenuItemBuilder::with_id("settings", "Settings")
        .build(app_handle)?;
    let test_item = MenuItemBuilder::with_id("test", "Test Overlay (10s)")
        .build(app_handle)?;
    let pause_item = MenuItemBuilder::with_id("pause", "Pause")
        .build(app_handle)?;
    let resume_item = MenuItemBuilder::with_id("resume", "Resume")
        .build(app_handle)?;
    let interval_15 = MenuItemBuilder::with_id("interval_15", "15 min")
        .build(app_handle)?;
    let interval_30 = MenuItemBuilder::with_id("interval_30", "30 min")
        .build(app_handle)?;
    let interval_45 = MenuItemBuilder::with_id("interval_45", "45 min")
        .build(app_handle)?;
    let interval_60 = MenuItemBuilder::with_id("interval_60", "60 min")
        .build(app_handle)?;

    let interval_menu = SubmenuBuilder::new(app_handle, "Interval")
        .items(&[&interval_15, &interval_30, &interval_45, &interval_60])
        .build()?;

    let quit_item = MenuItemBuilder::with_id("quit", "Quit")
        .build(app_handle)?;

    let menu = MenuBuilder::new(app_handle)
        .item(&settings_item)
        .item(&test_item)
        .item(&interval_menu)
        .item(&pause_item)
        .item(&resume_item)
        .item(&quit_item)
        .build()?;

    let _tray = TrayIconBuilder::new()
        .icon(app_handle.default_window_icon().unwrap().clone())
        .menu(&menu)
        .tooltip("Break Reminder")
        .on_menu_event(|app_handle, event| {
            let id = event.id().as_ref();
            match id {
                "settings" => {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        window.show().ok();
                        window.set_focus().ok();
                    }
                }
                "test" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    let mut timer = t.lock().unwrap();
                    timer.total_seconds = 10;
                    timer.elapsed_seconds = 0;
                    timer.paused = false;
                    timer.overlay_active = false;
                }
                "pause" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    t.lock().unwrap().paused = true;
                }
                "resume" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    t.lock().unwrap().paused = false;
                }
                "interval_15" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    let mut timer = t.lock().unwrap();
                    timer.total_seconds = 15 * 60;
                    timer.elapsed_seconds = 0;
                    timer.paused = false;
                    if let Some(c) = app_handle.try_state::<Arc<Mutex<AppConfig>>>() {
                        let mut config = c.lock().unwrap();
                        config.timer_interval_minutes = 15;
                        save_config(&config);
                    }
                }
                "interval_30" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    let mut timer = t.lock().unwrap();
                    timer.total_seconds = 30 * 60;
                    timer.elapsed_seconds = 0;
                    timer.paused = false;
                    if let Some(c) = app_handle.try_state::<Arc<Mutex<AppConfig>>>() {
                        let mut config = c.lock().unwrap();
                        config.timer_interval_minutes = 30;
                        save_config(&config);
                    }
                }
                "interval_45" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    let mut timer = t.lock().unwrap();
                    timer.total_seconds = 45 * 60;
                    timer.elapsed_seconds = 0;
                    timer.paused = false;
                    if let Some(c) = app_handle.try_state::<Arc<Mutex<AppConfig>>>() {
                        let mut config = c.lock().unwrap();
                        config.timer_interval_minutes = 45;
                        save_config(&config);
                    }
                }
                "interval_60" => {
                    let t = app_handle.state::<Arc<Mutex<TimerState>>>();
                    let mut timer = t.lock().unwrap();
                    timer.total_seconds = 60 * 60;
                    timer.elapsed_seconds = 0;
                    timer.paused = false;
                    if let Some(c) = app_handle.try_state::<Arc<Mutex<AppConfig>>>() {
                        let mut config = c.lock().unwrap();
                        config.timer_interval_minutes = 60;
                        save_config(&config);
                    }
                }
                "quit" => {
                    app_handle.exit(0);
                }
                _ => {}
            }
        })
        .build(app_handle)?;

    Ok(())
}
