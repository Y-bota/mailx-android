//! Android has no menu-bar status item; the tray is a desktop concept.
#![allow(dead_code)]

use tauri::AppHandle;

#[derive(Default)]
pub(crate) struct TrayState {}

pub(crate) fn setup(_app: &AppHandle) {}

pub(crate) fn refresh(_app: &AppHandle) {}

pub(crate) fn background(_app: &AppHandle) {}

pub(crate) fn foreground(_app: &AppHandle) {}

pub(crate) fn unread(_app: &AppHandle) {}

pub(crate) fn session_locked(_app: &AppHandle) -> bool {
    false
}

pub(crate) fn set_unread(_app: &AppHandle, _count: u32) {}

pub(crate) fn new_mail(_app: &AppHandle, _mail: &mailx_core::NewMail) {}

pub(crate) fn stop_flashing(_app: &AppHandle) {}

pub(crate) fn settings_changed(_app: &AppHandle, _snapshot: &mailx_core::SettingsSnapshot) {}
