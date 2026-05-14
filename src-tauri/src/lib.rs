use config::{load_config, media_dir, save_config, AppConfig};
use overlay::{dismiss_overlay, show_overlay};
use std::sync::{Arc, Mutex};
use tauri::{Listener, Manager};
use timer::{reset_timer, start_timer, TimerState};

mod config;
mod overlay;
mod timer;
mod tray;

#[tauri::command]
fn get_config(state: tauri::State<Arc<Mutex<AppConfig>>>) -> AppConfig {
    state.lock().unwrap().clone()
}

#[tauri::command]
fn set_config(
    state: tauri::State<Arc<Mutex<AppConfig>>>,
    timer: tauri::State<Arc<Mutex<TimerState>>>,
    config: AppConfig,
) {
    let mut t = timer.lock().unwrap();
    t.total_seconds = config.timer_interval_minutes as u64 * 60;
    t.elapsed_seconds = 0;
    let mut c = state.lock().unwrap();
    *c = config.clone();
    save_config(&config);
}

#[tauri::command]
fn close_settings(app_handle: tauri::AppHandle) {
    if let Some(window) = app_handle.get_webview_window("main") {
        window.hide().ok();
    }
}

#[tauri::command]
fn check_password(state: tauri::State<Arc<Mutex<AppConfig>>>, password: String) -> bool {
    state.lock().unwrap().password == password
}

#[tauri::command]
fn dismiss(
    app_handle: tauri::AppHandle,
    config: tauri::State<Arc<Mutex<AppConfig>>>,
    timer: tauri::State<Arc<Mutex<TimerState>>>,
) {
    dismiss_overlay(&app_handle);
    let interval = config.lock().unwrap().timer_interval_minutes as u64 * 60;
    let mut t = timer.lock().unwrap();
    t.elapsed_seconds = 0;
    t.overlay_active = false;
    t.paused = false;
    t.total_seconds = interval;
}

#[tauri::command]
fn get_timer_state(timer: tauri::State<Arc<Mutex<TimerState>>>) -> (u64, u64, bool, bool) {
    let t = timer.lock().unwrap();
    (t.total_seconds, t.elapsed_seconds, t.paused, t.overlay_active)
}

#[tauri::command]
fn pause_timer(timer: tauri::State<Arc<Mutex<TimerState>>>) {
    timer.lock().unwrap().paused = true;
}

#[tauri::command]
fn resume_timer(timer: tauri::State<Arc<Mutex<TimerState>>>) {
    timer.lock().unwrap().paused = false;
}

#[tauri::command]
fn set_timer_interval(
    timer: tauri::State<Arc<Mutex<TimerState>>>,
    state: tauri::State<Arc<Mutex<AppConfig>>>,
    minutes: u32,
) {
    let mut t = timer.lock().unwrap();
    t.total_seconds = (minutes as u64) * 60;
    t.elapsed_seconds = 0;
    let mut config = state.lock().unwrap();
    config.timer_interval_minutes = minutes;
    save_config(&config);
}

#[derive(serde::Serialize)]
struct MediaFilesResult {
    files: Vec<String>,
    folder: String,
    exists: bool,
    count: usize,
}

#[tauri::command]
fn get_media_files(state: tauri::State<Arc<Mutex<AppConfig>>>) -> MediaFilesResult {
    let config = state.lock().unwrap();
    let folder = config
        .media_folder
        .clone()
        .unwrap_or_else(|| media_dir().to_string_lossy().to_string());

    let dir = std::path::PathBuf::from(&folder);
    let exists = dir.exists();

    let mut files: Vec<String> = if exists {
        std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let path = e.path();
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                matches!(
                    ext.to_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "webm" | "mp4"
                )
            })
            .map(|e| e.path().to_string_lossy().to_string())
            .collect()
    } else {
        vec![]
    };
    files.sort();
    let count = files.len();

    MediaFilesResult {
        files,
        folder,
        exists,
        count,
    }
}

#[tauri::command]
fn get_rest_duration(state: tauri::State<Arc<Mutex<AppConfig>>>) -> u32 {
    state.lock().unwrap().rest_duration_seconds
}

#[tauri::command]
fn get_slideshow_interval(state: tauri::State<Arc<Mutex<AppConfig>>>) -> u32 {
    state.lock().unwrap().slideshow_interval
}

#[tauri::command]
fn get_autostart(state: tauri::State<Arc<Mutex<AppConfig>>>) -> bool {
    state.lock().unwrap().autostart
}

#[tauri::command]
fn set_autostart(state: tauri::State<Arc<Mutex<AppConfig>>>, enable: bool) {
    let mut config = state.lock().unwrap();
    config.autostart = enable;
    apply_autostart(enable);
    save_config(&config);
}

fn apply_autostart(enable: bool) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER,
            KEY_WRITE, REG_SZ,
        };
        use windows::core::w;

        let run_key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let value_name = w!("BreakReminder");

        let exe_path = std::env::current_exe().unwrap_or_default();
        let exe_str = format!("\"{}\"", exe_path.display());

        unsafe {
            let mut hkey = std::mem::zeroed();
            if RegOpenKeyExW(HKEY_CURRENT_USER, run_key, 0, KEY_WRITE, &mut hkey).is_ok() {
                if enable {
                    let data = exe_str.as_bytes();
                    RegSetValueExW(hkey, value_name, 0, REG_SZ, Some(data)).ok();
                } else {
                    RegDeleteValueW(hkey, value_name).ok();
                }
                RegCloseKey(hkey);
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = load_config();
    let _ = std::fs::create_dir_all(config::default_media_folder());
    let interval = config.timer_interval_minutes as u64 * 60;

    let timer_state = Arc::new(Mutex::new(TimerState {
        total_seconds: interval,
        elapsed_seconds: 0,
        paused: false,
        overlay_active: false,
    }));
    let config_state = Arc::new(Mutex::new(config.clone()));

    if config.autostart {
        apply_autostart(true);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .manage(timer_state.clone())
        .manage(config_state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();
            tray::build_tray(&handle)?;
            start_timer(handle.clone());

            let app_handle = handle.clone();
            app.listen("timer-expired", move |_event| {
                show_overlay(&app_handle);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_config,
            close_settings,
            check_password,
            dismiss,
            get_timer_state,
            pause_timer,
            resume_timer,
            set_timer_interval,
            get_media_files,
            get_rest_duration,
            get_slideshow_interval,
            get_autostart,
            set_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running application");
}
