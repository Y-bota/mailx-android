//! The Android launcher badge needs a native plugin; nothing is shown today.
#![allow(dead_code)]

pub(crate) const SUPPORTED: bool = false;

pub(crate) fn setup(_app: &tauri::AppHandle) {}

pub(crate) fn refresh(_app: &tauri::AppHandle) {}

pub(crate) fn reapply(_app: &tauri::AppHandle) {}
