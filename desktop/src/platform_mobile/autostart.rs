//! Launch-at-login is a desktop concept; the Android launcher owns app starts.
#![allow(dead_code)]

use mailx_core::{ApiResult, AppError, ErrorCode};
use serde::Serialize;
use tauri::{AppHandle, Runtime, WebviewWindow};

use crate::commands::respond;

#[derive(Default)]
pub(crate) struct StartupIntent;

pub(crate) fn foreground_environment(mut environment: tauri::Env) -> tauri::Env {
    environment
}

pub(crate) fn user_activated<R: Runtime>(_app: &AppHandle<R>) -> bool {
    true
}

pub(crate) fn record_activation<R: Runtime>(_app: &AppHandle<R>) {}

pub(crate) struct AutostartState {}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    enabled: bool,
    available: bool,
}

impl AutostartState {
    pub(crate) fn new(_app: &AppHandle) -> Self {
        Self {}
    }
}

pub(crate) fn is_login_launch(_args: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    false
}

pub(crate) fn prepare_startup(_app: &AppHandle) {}

#[tauri::command]
pub(crate) async fn autostart_get(_window: WebviewWindow) -> Result<ApiResult<Snapshot>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn autostart_set(_window: WebviewWindow) -> Result<ApiResult<Snapshot>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}
