#!/usr/bin/env bash
# Starts a tiny foreground service so Android keeps the process — and with it
# the Rust sync loop and every notification it posts — alive once MailX leaves
# the screen. Runs after `tauri android init`, because init overwrites the
# generated project.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
gen="$root/src-tauri/gen/android"
main_dir="$gen/app/src/main"

manifest="$(find "$main_dir" -maxdepth 1 -name AndroidManifest.xml -type f 2>/dev/null | head -n 1)"
activity="$(find "$main_dir" -name MainActivity.kt -type f 2>/dev/null | head -n 1)"

if [[ -z "$manifest" ]] || [[ -z "$activity" ]]; then
  echo "android project not found under $gen; run tauri android init first" >&2
  echo "manifest=${manifest:-<none>} activity=${activity:-<none>}" >&2
  find "$main_dir" -maxdepth 3 -print 2>/dev/null | head -n 40 >&2
  exit 1
fi

package_name="$(sed -n 's/^package \(.*\)$/\1/p' "$activity" | head -n 1)"
service="$(dirname "$activity")/MailXSyncService.kt"
echo "package=$package_name manifest=$manifest activity=$activity"

cat > "$service" <<KOTLIN
package $package_name

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder

/**
 * Keeps MailX's process alive in the background.
 *
 * Android ends an idle app within minutes, which also ends the Rust sync loop
 * and every notification it would have posted. A foreground service keeps both
 * alive; the channel is IMPORTANCE_LOW so the persistent line stays silent.
 */
class MailXSyncService : Service() {
  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    createChannel()
    val notification = buildNotification()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
    } else {
      startForeground(NOTIFICATION_ID, notification)
    }
    return START_STICKY
  }

  private fun createChannel() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val manager = getSystemService(NotificationManager::class.java)
    val channel = NotificationChannel(CHANNEL_ID, "后台同步", NotificationManager.IMPORTANCE_LOW)
    channel.setShowBadge(false)
    manager.createNotificationChannel(channel)
  }

  private fun buildNotification(): Notification {
    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(this, CHANNEL_ID)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(this).setPriority(Notification.PRIORITY_LOW)
    }
    return builder
      .setContentTitle("MailX")
      .setContentText("正在接收新邮件")
      .setSmallIcon(android.R.drawable.stat_notify_sync)
      .setOngoing(true)
      .build()
  }

  companion object {
    private const val CHANNEL_ID = "mailx_background_sync"
    private const val NOTIFICATION_ID = 7101
  }
}
KOTLIN

python3 - "$manifest" "$activity" <<'PY'
import pathlib, sys

manifest, activity = (pathlib.Path(argument) for argument in sys.argv[1:3])

text = manifest.read_text()
for permission in (
    "android.permission.FOREGROUND_SERVICE",
    "android.permission.FOREGROUND_SERVICE_DATA_SYNC",
):
    if permission not in text:
        text = text.replace(
            '    <uses-permission android:name="android.permission.INTERNET" />',
            '    <uses-permission android:name="android.permission.INTERNET" />\n'
            f'    <uses-permission android:name="{permission}" />',
            1,
        )
if "MailXSyncService" not in text:
    text = text.replace(
        "    </application>",
        '        <service\n'
        '            android:name=".MailXSyncService"\n'
        '            android:exported="false"\n'
        '            android:foregroundServiceType="dataSync" />\n'
        "    </application>",
        1,
    )
manifest.write_text(text)

text = activity.read_text()
if "MailXSyncService" not in text:
    text = text.replace(
        "import android.os.Bundle",
        "import android.content.Intent\nimport android.os.Build\nimport android.os.Bundle",
        1,
    )
    text = text.replace(
        "    super.onCreate(savedInstanceState)\n  }",
        "    super.onCreate(savedInstanceState)\n"
        "    startSyncService()\n"
        "  }\n"
        "\n"
        "  private fun startSyncService() {\n"
        "    val intent = Intent(this, MailXSyncService::class.java)\n"
        "    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {\n"
        "      startForegroundService(intent)\n"
        "    } else {\n"
        "      startService(intent)\n"
        "    }\n"
        "  }",
        1,
    )
activity.write_text(text)
PY

grep -q "MailXSyncService" "$manifest"
grep -q "startSyncService()" "$activity"
echo "foreground sync service wired into $package_name"