#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod encoder;
mod automation;
mod automation_product;

use encoder::{encode, Encoded, Progress, Quality, Tools};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{ipc::Channel, Manager};

#[derive(Default)]
struct Job {
    active: bool,
    closing: Arc<AtomicBool>,
}

impl Job {
    fn stop_if_active(&self) -> bool {
        if self.active {
            self.closing.store(true, Ordering::Release);
        }
        self.active
    }
}

#[tauri::command]
async fn compress(
    window: tauri::Window,
    input: PathBuf,
    folder: Option<PathBuf>,
    quality: Option<Quality>,
    progress: Channel<Progress>,
) -> Result<Encoded, String> {
    let state = window.state::<Mutex<Job>>();
    let closing = {
        let mut job = state.lock().map_err(|_| "busy")?;
        if job.active || job.closing.load(Ordering::Acquire) {
            return Err("busy".into());
        }
        job.active = true;
        job.closing.clone()
    };
    let result = tauri::async_runtime::spawn_blocking(move || {
        let executable = std::env::current_exe().map_err(|_| "tools")?;
        let tools = Tools::beside(&executable)?;
        encode(
            &tools,
            &input,
            folder.as_deref(),
            quality.unwrap_or_default(),
            &closing,
            |p| {
                let _ = progress.send(p);
            },
        )
    })
    .await
    .unwrap_or_else(|_| Err("encode".into()));
    let mut job = state.lock().map_err(|_| "busy")?;
    job.active = false;
    let close = job.closing.load(Ordering::Acquire);
    drop(job);
    if close {
        let _ = window.destroy();
    }
    result
}

#[tauri::command]
fn open_website(url: String) -> Result<(), String> {
    match url.as_str() {
        "https://norin.media/"
        | "https://jpro.studio/"
        | "https://webbproffs.se/"
        | "https://github.com/Norin-Media/Shrink" => {
            tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
        }
        _ => Err("Unknown website".into()),
    }
}

#[tauri::command]
fn reveal(path: PathBuf) -> Result<(), String> {
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(|e| e.to_string())
}

fn main() {
    automation::run_if_requested();
    tauri::Builder::default()
        .manage(automation::Api::default())
        .manage(Mutex::new(Job::default()))
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if let Ok(job) = window.state::<Mutex<Job>>().lock() {
                    if job.stop_if_active() {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![compress, reveal, open_website, automation::mcp_config, automation::start_api, automation::stop_api, automation::api_connection])
        .build(tauri::generate_context!())
        .expect("failed to start Shrink")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if let Ok(job) = app.state::<Mutex<Job>>().lock() {
                    if job.stop_if_active() {
                        api.prevent_exit();
                    }
                }
            }
        });
}
