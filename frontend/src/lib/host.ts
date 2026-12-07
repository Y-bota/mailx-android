import { isTauri } from '@tauri-apps/api/core'

/**
 * True inside the Tauri Android host. Phones have one fullscreen webview, no
 * window chrome and no composer windows, so the page takes over those duties.
 */
export const androidHost = isTauri() && /Android/i.test(navigator.userAgent)
