//! Android notifications are not wired up in this first port; every entry point
//! stays a no-op so the rest of the host keeps its shape.
#![allow(dead_code)]

use std::sync::Arc;

use mailx_core::{
    NewMail, NotificationSettings, NotificationSound, OutboxChanged, SettingsSnapshot, SnoozeDue,
    SupportedLocale,
};
use serde::Serialize;
use tauri::AppHandle;

pub(crate) const OPEN_EVENT: &str = "mailx://notification-open";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpenRequest {
    pub(crate) account_id: String,
    pub(crate) email_id: Option<String>,
    pub(crate) outbox_id: Option<String>,
}

#[derive(Default)]
pub(crate) struct AccountNotifications {}

impl AccountNotifications {
    pub(crate) fn retire(&self, _account_id: &str) {}
}

pub(crate) fn setup(_app: &AppHandle, _accounts: Arc<AccountNotifications>) {}

pub(crate) fn on_click(_app: &AppHandle) {}

pub(crate) fn send_result(
    _app: &AppHandle,
    _change: OutboxChanged,
    _accounts: Arc<AccountNotifications>,
    _lookup: impl FnOnce() -> Option<(NotificationSettings, Option<String>, SupportedLocale)>
    + Send
    + 'static,
) {
}

pub(crate) fn new_mail(_app: &AppHandle, _mail: NewMail, _accounts: Arc<AccountNotifications>) {}

pub(crate) fn snooze_due(_app: &AppHandle, _due: SnoozeDue, _accounts: Arc<AccountNotifications>) {}

pub(crate) fn retire_codes(_app: &AppHandle, _account_id: &str) {}

pub(crate) fn retire_open_targets(_app: &AppHandle, _account_id: &str) {}

pub(crate) fn open_email(_app: &AppHandle, _account_id: &str, _email_id: &str) -> bool {
    false
}

pub(crate) fn settings_changed(_app: &AppHandle, _snapshot: &SettingsSnapshot) {}

pub(crate) fn test(
    _app: &AppHandle,
    _settings: &NotificationSettings,
    _locale: SupportedLocale,
) {
}

pub(crate) fn preview(_sound: NotificationSound) {}

pub(crate) fn write_verification_code(
    _app: &AppHandle,
    _snapshot: &SettingsSnapshot,
    _email_id: &str,
    _recognition_id: &str,
    _native_token: Option<&str>,
    write: impl FnOnce() -> Result<(), mailx_core::AppError>,
) -> Result<bool, mailx_core::AppError> {
    write()?;
    Ok(true)
}

pub(crate) fn show_code_undo(
    _app: &AppHandle,
    _token: String,
    _expires_in: std::time::Duration,
    _locale: SupportedLocale,
) -> Result<(), ()> {
    Err(())
}

pub(crate) fn show_code_undo_unavailable(_app: &AppHandle, _locale: SupportedLocale) {}

pub(crate) fn show_code_cleanup_failed(_app: &AppHandle, _locale: SupportedLocale) {}
