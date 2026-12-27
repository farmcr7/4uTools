mod portable;
mod trust;
use portable::{portable_count, portable_roots};
mod apps;
mod media;
use media::{export_report, open_mtp};
mod adb_server;
mod android;
mod device;
mod engine;
mod errors;
mod files;
mod process;
mod store;
mod tools;
use engine::{Job, Queue, Request};
use serde_json::{json, Value};
use store::Store;
use tauri::{AppHandle, Emitter, Manager};
use tools::Tool;

use device::{
    discover_devices, inspect_device as inspect_registered_device, Device, DeviceRegistry,
    DeviceSnapshot, DeviceTarget,
};
use errors::{AppError, ErrorCode};
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Default)]
struct AppState {
    devices: Arc<Mutex<DeviceRegistry>>,
}

#[tauri::command]
async fn list_devices(state: State<'_, AppState>) -> Result<DeviceSnapshot, AppError> {
    let registry = Arc::clone(&state.devices);
    tauri::async_runtime::spawn_blocking(move || discover_devices(&registry))
        .await
        .map_err(|_| AppError::new(ErrorCode::InternalError))
}

#[tauri::command]
fn inspect_device(target: DeviceTarget, state: State<'_, AppState>) -> Result<Device, AppError> {
    inspect_registered_device(&state.devices, target)
}

fn catalog(db: &Store) -> store::Result<Value> {
    let catalog = if db.get("locale")?.as_deref() == Some("ar") {
        include_str!("../../src/locales/ar.json")
    } else {
        include_str!("../../src/locales/en.json")
    };
    serde_json::from_str(catalog).map_err(|_| "internal")
}
fn native_confirm(db: &Store, action: &str, warning: &str, subject: &str) -> store::Result<()> {
    confirm_with(&catalog(db)?, action, warning, subject)
}
fn confirm_with(words: &Value, action: &str, warning: &str, subject: &str) -> store::Result<()> {
    let title = words[action].as_str().ok_or("internal")?;
    let warning = words[warning].as_str().ok_or("internal")?;
    if subject.chars().any(|c| {
        matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') || (c.is_control() && c != '\n')
    }) {
        return Err("invalid");
    }
    let answer = rfd::MessageDialog::new()
        .set_title(format!("4uTools · {title}"))
        .set_description(format!("{title}\n{subject}\n\n{warning}"))
        .set_buttons(rfd::MessageButtons::OkCancel)
        .set_level(rfd::MessageLevel::Warning)
        .show();
    if answer == rfd::MessageDialogResult::Ok {
        Ok(())
    } else {
        Err("cancelled")
    }
}
#[derive(Default)]
struct Pending(Mutex<Option<Tool>>);

#[tauri::command]
async fn candidate(name: String, custom: bool, pending: State<'_, Pending>) -> store::Result<Tool> {
    let tool = tauri::async_runtime::spawn_blocking(move || Tool::candidate(&name, custom))
        .await
        .map_err(|_| "internal")??;
    *pending.0.lock().map_err(|_| "internal")? = Some(tool.clone());
    Ok(tool)
}
#[tauri::command]
async fn approve(app: AppHandle, tool: Tool) -> store::Result<Tool> {
    tauri::async_runtime::spawn_blocking(move || {
        let t = app
            .state::<Pending>()
            .0
            .lock()
            .map_err(|_| "internal")?
            .take()
            .ok_or("invalid")?;
        if t != tool {
            return Err("invalid");
        }
        let words = catalog(&app.state::<Store>())?;
        let signature = words[match t.signed {
            Some(true) => "signed",
            Some(false) => "untrusted",
            None => "noSignature",
        }]
        .as_str()
        .ok_or("internal")?;
        native_confirm(
            &app.state::<Store>(),
            "approve",
            "trust",
            &format!(
                "{}\n{}\n{}\n{}\n{signature}",
                t.path.display(),
                t.hash,
                t.source,
                t.summary()
            ),
        )?;
        app.state::<Queue>()
            .idle(|| t.approve(&app.state::<Store>()))
    })
    .await
    .map_err(|_| "internal")?
}
#[tauri::command]
fn revoke(name: String, q: State<'_, Queue>, db: State<'_, Store>) -> store::Result<()> {
    if !tools::NAMES.contains(&name.as_str()) {
        return Err("invalid");
    }
    q.idle(|| db.forget(&name))
}
#[tauri::command]
async fn verify_tool(name: String, app: AppHandle) -> store::Result<bool> {
    if !tools::NAMES.contains(&name.as_str()) {
        return Err("invalid");
    }
    tauri::async_runtime::spawn_blocking(move || {
        let t = Tool::load(&app.state::<Store>(), &name)?;
        t.verified(&Default::default())?;
        if name == "scrcpy" {
            t.screen_server()?;
        }
        Ok(true)
    })
    .await
    .map_err(|_| "internal")?
}
#[tauri::command]
fn settings(db: State<'_, Store>) -> store::Result<Value> {
    Ok(
        json!({"channel":db.get("channel")?,"evidence":db.evidence()?,"tools":tools::NAMES.iter().filter_map(|k|Tool::load(&db,k).ok()).collect::<Vec<_>>(),"theme":db.get("theme")?,"locale":db.get("locale")?,"welcome":db.get("welcome")?,"backup":db.get("backup")?,"platform":std::env::consts::OS}),
    )
}
#[tauri::command]
async fn preference(key: String, value: String, db: State<'_, Store>) -> store::Result<()> {
    match (key.as_str(), value.as_str()) {
        ("channel", "stable" | "preview")
        | ("theme", "light" | "dark" | "system")
        | ("locale", "en" | "ar")
        | ("welcome", "done") => db.set(&key, &value),
        ("backup", _) => {
            let p = tauri::async_runtime::spawn_blocking(|| rfd::FileDialog::new().pick_folder())
                .await
                .map_err(|_| "internal")?
                .ok_or("cancelled")?;
            db.set("backup", p.to_str().ok_or("invalid")?)
        }
        _ => Err("invalid"),
    }
}
#[tauri::command]
fn history(db: State<'_, Store>, backups: Option<bool>) -> store::Result<Value> {
    db.history(backups.unwrap_or(false))
}
#[tauri::command]
fn cancel(id: String, q: State<'_, Queue>) -> store::Result<()> {
    q.cancel(&id)
}
#[tauri::command]
async fn operate(
    app: AppHandle,
    request: Request,
    state: State<'_, AppState>,
) -> store::Result<Value> {
    let devices = state.devices.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let emit = |name: &str, value: Value| {
            let _ = app.emit(name, value);
        };
        let job = Job {
            db: &app.state::<Store>(),
            queue: &app.state::<Queue>(),
            plans: &app.state::<files::Plans>(),
            emit: &emit,
            id: uuid::Uuid::new_v4().to_string(),
            request,
            cancel: Default::default(),
            devices,
        };
        job.execute()
    })
    .await
    .map_err(|_| "internal")?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let guard = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(dir.join("instance.lock"))?;
            if guard.try_lock().is_err() {
                app.handle().exit(0);
                return Ok(());
            }
            app.manage(guard);
            app.manage(Store::open(&dir.join("metadata.sqlite3")).map_err(std::io::Error::other)?);
            Ok(())
        })
        .manage(files::Plans::default())
        .manage(Queue::default())
        .manage(Pending::default())
        .manage(AppState::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<Queue>().cancel_before_close() {
                    // Keep the runtime alive while child trees and temporary files unwind.
                    if window.state::<Queue>().provider.occupied() {
                        let _ = window.emit("portable-wait", ());
                    }
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            files::discard_plan,
            portable_count,
            portable_roots,
            open_mtp,
            export_report,
            list_devices,
            inspect_device,
            candidate,
            approve,
            revoke,
            verify_tool,
            settings,
            preference,
            history,
            cancel,
            operate
        ])
        .run(tauri::generate_context!())
        .expect("4uTools desktop runtime failed");
}
