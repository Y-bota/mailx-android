//! File dialogs.
//!
//! Desktop platforms show a modal file panel owned by the window that asked for
//! it. Mobile has no parented dialogs, and the system picker is a full-screen
//! activity, so the parent is simply omitted there.

use tauri::{AppHandle, Runtime, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};

pub(crate) fn file_dialog<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
) -> FileDialogBuilder<R> {
    let builder = app.dialog().file();
    #[cfg(not(target_os = "android"))]
    let builder = builder.set_parent(window);
    #[cfg(target_os = "android")]
    let _ = window;
    builder
}
