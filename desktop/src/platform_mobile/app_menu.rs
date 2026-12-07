//! The Android app has no native menu bar; the page draws its own navigation.
#![allow(dead_code)]

use mailx_core::{ApiResult, AppError, ErrorCode};
use serde::Serialize;
use tauri::{AppHandle, Builder, Runtime, WebviewWindow};

use crate::commands::respond;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MenuWindow {
    label: String,
    title: String,
    active: bool,
}

pub(crate) fn register<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder
}

pub(crate) fn windows_changed(_app: &AppHandle) {}

#[tauri::command]
pub(crate) async fn app_menu_update(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn app_menu_windows(
    _window: WebviewWindow,
) -> Result<ApiResult<Vec<MenuWindow>>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn app_menu_focus_window(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}

#[tauri::command]
pub(crate) async fn app_menu_main_action(_window: WebviewWindow) -> Result<ApiResult<()>, ()> {
    Ok(respond(Err(AppError::new(ErrorCode::Unsupported))))
}
