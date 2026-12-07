//! Automatic copy-to-clipboard of new mail codes is handled by the page on
//! Android; the desktop hook that watches new mail is not wired here.
#![allow(dead_code)]

use tauri::AppHandle;

#[derive(Default)]
pub(crate) struct AutoCopy {}

pub(crate) fn settings_changed(_app: &AppHandle, _snapshot: &mailx_core::SettingsSnapshot) {}

pub(crate) fn setup(_app: &AppHandle, _state: &crate::state::DesktopState) {}

pub(crate) fn new_mail(_app: &AppHandle, _mail: &mailx_core::NewMail) {}
