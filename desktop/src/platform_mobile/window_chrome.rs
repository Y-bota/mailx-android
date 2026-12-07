//! Android window handling.
//!
//! A phone has exactly one fullscreen webview and no title bar, so the desktop
//! chrome (custom decorations, window-state persistence, drag gestures) is not
//! reproduced. The frontend hides its title bar on Android and uses the system
//! status bar instead.

use mailx_core::Activity;
use serde::{Deserialize, Serialize};
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime, WebviewWindow, WebviewWindowBuilder};

pub(crate) const MAIN_WINDOW: &str = "main";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Platform {
    Macos,
    Windows,
    Linux,
    Mobile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub(crate) enum WindowButton {
    Minimize,
    Maximize,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowState {
    maximized: bool,
    fullscreen: bool,
    focused: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowChrome {
    platform: Platform,
    leading: Vec<WindowButton>,
    trailing: Vec<WindowButton>,
    state: WindowState,
    translucent: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum WindowAction {
    Minimize,
    ToggleMaximize,
    ToggleFullscreen,
    Close,
    StartDragging,
    TitleBarDoubleClick,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum WindowTheme {
    System,
    Light,
    Dark,
}

/// Size and position are owned by the Android window manager, so there is
/// nothing to save between launches.
pub(crate) fn window_state_plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("mailx-mobile-window-state").build()
}

/// The Android host creates its single webview from `tauri.conf.json`; this only
/// reports it once it exists.
pub(crate) fn create_main_window(app: &AppHandle, _visible: bool) -> tauri::Result<WebviewWindow> {
    app.get_webview_window(MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)
}

pub(crate) fn focus_existing_main_window<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.get_webview_window(MAIN_WINDOW).is_some()
}

/// The activity is always in front while Android lets this process run.
pub(crate) fn focus_main_window(_app: &AppHandle) {}

pub(crate) fn chrome(window: &WebviewWindow) -> WindowChrome {
    WindowChrome {
        platform: Platform::Mobile,
        leading: Vec::new(),
        trailing: Vec::new(),
        state: WindowState {
            maximized: false,
            fullscreen: window.is_fullscreen().unwrap_or(false),
            focused: true,
        },
        translucent: false,
    }
}

pub(crate) fn set_theme(window: &WebviewWindow, theme: WindowTheme) -> tauri::Result<()> {
    window.set_theme(match theme {
        WindowTheme::System => None,
        WindowTheme::Light => Some(tauri::Theme::Light),
        WindowTheme::Dark => Some(tauri::Theme::Dark),
    })
}

pub(crate) fn perform(window: &WebviewWindow, action: WindowAction) -> tauri::Result<()> {
    match action {
        WindowAction::Close => window.close(),
        WindowAction::ToggleFullscreen => window.set_fullscreen(!window.is_fullscreen()?),
        // No window controls and no drag regions on a phone.
        WindowAction::Minimize
        | WindowAction::ToggleMaximize
        | WindowAction::StartDragging
        | WindowAction::TitleBarDoubleClick => Ok(()),
    }
}

pub(crate) fn style_builder<'a, R: tauri::Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder
}

pub(crate) fn watch_state(_window: &WebviewWindow) {}

pub(crate) fn current_platform() -> Platform {
    Platform::Mobile
}

pub(crate) fn refresh_activity(app: &AppHandle) {
    if let Some(state) = app.try_state::<crate::state::DesktopState>() {
        state.set_activity(Activity::Active);
    }
}

pub(crate) fn any_active(activities: impl IntoIterator<Item = Activity>) -> Activity {
    if activities
        .into_iter()
        .any(|activity| activity == Activity::Active)
    {
        Activity::Active
    } else {
        Activity::Background
    }
}
