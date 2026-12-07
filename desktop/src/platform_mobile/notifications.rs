//! Android notifications: what the system is allowed to show. Everything else
//! here stays a no-op so the rest of the host keeps its shape.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mailx_core::{
    NewMail, NotificationSettings, NotificationSound, OutboxChanged, SettingsSnapshot, SnoozeDue,
    SupportedLocale,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::{Channel, Importance, NotificationExt};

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

pub(crate) fn new_mail(app: &AppHandle, mail: NewMail, _accounts: Arc<AccountNotifications>) {
    // Preferences live in the host state; without them nothing is shown.
    let Some(state) = app.try_state::<crate::state::DesktopState>() else {
        return;
    };
    let Some((settings, locale)) = state.notification_settings() else {
        return;
    };
    if !settings.enabled || settings.muted_accounts.contains(&mail.account_id) {
        return;
    }
    let (title, body) = if settings.show_preview {
        let subject = mail
            .messages
            .first()
            .map(|message| message.subject.clone())
            .unwrap_or_default();
        let body = if subject.is_empty() {
            locale.new_mail(mail.count)
        } else {
            format!("{} — {subject}", locale.new_mail(mail.count))
        };
        (mail.account_name.clone(), body)
    } else {
        ("MailX".to_owned(), locale.new_mail(mail.count))
    };
    show(app, title, body, !matches!(settings.sound, NotificationSound::None));
}

const CHANNEL_ID: &str = "mailx_new_mail";
const SILENT_CHANNEL_ID: &str = "mailx_new_mail_silent";

static CHANNEL_READY: AtomicBool = AtomicBool::new(false);
static SILENT_READY: AtomicBool = AtomicBool::new(false);

/// A high-importance channel is what makes Android show the heads-up banner
/// instead of only a line in the status bar; it also carries the sound, so
/// "off" needs a channel of its own — a channel's sound cannot be changed once
/// it exists.
fn ensure_channel(app: &AppHandle, silent: bool) {
    let ready = if silent { &SILENT_READY } else { &CHANNEL_READY };
    if ready.load(Ordering::Relaxed) {
        return;
    }
    let builder = if silent {
        Channel::builder(SILENT_CHANNEL_ID, "MailX 新邮件（静音）")
    } else {
        Channel::builder(CHANNEL_ID, "MailX 新邮件").sound("default")
    };
    let channel = builder.importance(Importance::High).vibration(!silent).build();
    if app.notification().create_channel(channel).is_ok() {
        ready.store(true, Ordering::Relaxed);
    }
}

fn show(app: &AppHandle, title: String, body: String, sound: bool) -> bool {
    ensure_channel(app, !sound);
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .channel_id(if sound { CHANNEL_ID } else { SILENT_CHANNEL_ID })
        .show()
        .is_ok()
}

pub(crate) fn snooze_due(_app: &AppHandle, _due: SnoozeDue, _accounts: Arc<AccountNotifications>) {}

pub(crate) fn retire_codes(_app: &AppHandle, _account_id: &str) {}

pub(crate) fn retire_open_targets(_app: &AppHandle, _account_id: &str) {}

pub(crate) fn open_email(_app: &AppHandle, _account_id: &str, _email_id: &str) -> bool {
    false
}

pub(crate) fn settings_changed(_app: &AppHandle, _snapshot: &SettingsSnapshot) {}

pub(crate) fn test(
    app: &AppHandle,
    settings: &NotificationSettings,
    locale: SupportedLocale,
) -> bool {
    let (title, body) = if settings.show_preview {
        ("MailX".to_owned(), locale.test_notification())
    } else {
        ("MailX".to_owned(), locale.new_mail(1))
    };
    show(app, title, body, !matches!(settings.sound, NotificationSound::None))
}

/// There is no audio player here, so hearing a tone means posting a notification
/// through the channel that carries it — the same one real mail uses.
pub(crate) fn preview(app: &AppHandle, sound: NotificationSound) {
    show(
        app,
        "MailX 提示音".to_owned(),
        "这是当前提示音的效果。".to_owned(),
        !matches!(sound, NotificationSound::None),
    );
}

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
