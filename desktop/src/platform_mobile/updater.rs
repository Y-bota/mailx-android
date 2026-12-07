//! In-app updates are a desktop feature; Android installs through the APK.
#![allow(dead_code)]

use mailx_core::{ApiResult, AppError, ErrorCode, SettingsSnapshot};
use tauri::{AppHandle, WebviewWindow};

use crate::commands::respond;

#[derive(Default)]
pub(crate) struct UpdaterState {}

pub(crate) fn settings_changed(_app: &AppHandle, _settings: &SettingsSnapshot) {}

pub(crate) fn on_exit(_app: &AppHandle) {}

pub(crate) fn cancel_restart(_app: &AppHandle) {}

pub(crate) fn start_scheduler(_app: &AppHandle) {}

#[tauri::command]
pub(crate) async fn updater_get_state(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn updater_acknowledge_installed(
    _window: WebviewWindow,
) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn updater_check(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn updater_download(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn updater_cancel(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn updater_restart(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}
