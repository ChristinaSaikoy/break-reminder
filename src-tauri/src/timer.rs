use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub struct TimerState {
    pub total_seconds: u64,
    pub elapsed_seconds: u64,
    pub paused: bool,
    pub overlay_active: bool,
}

pub fn start_timer(app_handle: AppHandle) {
    let state = {
        let guard = app_handle.state::<Arc<Mutex<TimerState>>>();
        Arc::clone(&guard)
    };

    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(1));
        let mut timer = state.lock().unwrap();
        if timer.paused || timer.overlay_active {
            continue;
        }
        timer.elapsed_seconds += 1;
        if timer.elapsed_seconds >= timer.total_seconds {
            timer.overlay_active = true;
            drop(timer);
            app_handle.emit("timer-expired", ()).ok();
        }
    });
}

pub fn reset_timer(app_handle: &AppHandle) {
    let guard = app_handle.state::<Arc<Mutex<TimerState>>>();
    let mut timer = guard.lock().unwrap();
    timer.elapsed_seconds = 0;
    timer.overlay_active = false;
    timer.paused = false;
}
