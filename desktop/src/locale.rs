//! Platform locale detection stays in the desktop host.
use mailx_core::SupportedLocale;

/// The page reports its own language; the host default is English until then.
#[cfg(target_os = "android")]
pub(crate) fn system_locale() -> SupportedLocale {
    SupportedLocale::from_system_tag(None)
}

#[cfg(not(target_os = "android"))]
pub(crate) fn system_locale() -> SupportedLocale {
    use std::sync::OnceLock;
    static LOCALE: OnceLock<SupportedLocale> = OnceLock::new();
    *LOCALE.get_or_init(|| SupportedLocale::from_system_tag(sys_locale::get_locale().as_deref()))
}
