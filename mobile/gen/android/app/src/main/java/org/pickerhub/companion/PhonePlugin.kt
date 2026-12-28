package org.pickerhub.companion

import android.Manifest
import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import android.webkit.MimeTypeMap
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class ShareArgs {
  lateinit var path: String
}

@InvokeArg
class EdgesArgs {
  var light: Boolean = false
}

/** What the companion's Rust side asks of Android (mobile/src/phone.rs). */
@TauriPlugin
class PhonePlugin(private var activity: Activity) : Plugin(activity) {
  /** The activity on screen now: Android may have replaced the one this plugin was made with. */
  override fun onResume(activity: AppCompatActivity) {
    this.activity = activity
  }

  /** Hands a file from the app's cache to whichever app the user picks. That app may read this file only. */
  @Command
  fun share(invoke: Invoke) {
    val file = File(invoke.parseArgs(ShareArgs::class.java).path)
    val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
    val send = Intent(Intent.ACTION_SEND).apply {
      type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension.lowercase()) ?: "application/octet-stream"
      putExtra(Intent.EXTRA_STREAM, uri)
      clipData = ClipData.newRawUri(file.name, uri)
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    activity.startActivity(Intent.createChooser(send, file.name))
    invoke.resolve()
  }

  /** Asked after a refusal. Refused for good, Android shows no question any more, and says so here. */
  @Command
  fun camera(invoke: Invoke) {
    val permission = Manifest.permission.CAMERA
    invoke.resolve(JSObject().apply {
      put("allowed", ContextCompat.checkSelfPermission(activity, permission) == PackageManager.PERMISSION_GRANTED)
      put("ask", ActivityCompat.shouldShowRequestPermissionRationale(activity, permission))
    })
  }

  @Command
  fun leave(invoke: Invoke) {
    activity.moveTaskToBack(true)
    invoke.resolve()
  }

  @Command
  fun settings(invoke: Invoke) {
    activity.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", activity.packageName, null)))
    invoke.resolve()
  }

  /** The page is drawn under the system bars: this is how much of it they cover, in CSS pixels. With the keyboard
   *  open the page ends above it, and nothing covers its lower edge. */
  @Command
  fun edges(invoke: Invoke) {
    val light = invoke.parseArgs(EdgesArgs::class.java).light
    activity.runOnUiThread {
      val view = activity.window.decorView
      WindowCompat.getInsetsController(activity.window, view).apply {
        isAppearanceLightStatusBars = light
        isAppearanceLightNavigationBars = light
      }
      val kinds = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      val insets = ViewCompat.getRootWindowInsets(view)
      val bars = insets?.getInsets(kinds)
      val typing = insets?.isVisible(WindowInsetsCompat.Type.ime()) ?: false
      val density = activity.resources.displayMetrics.density.toDouble()
      invoke.resolve(JSObject().apply {
        put("top", (bars?.top ?: 0) / density)
        put("right", (bars?.right ?: 0) / density)
        put("bottom", if (typing) 0.0 else (bars?.bottom ?: 0) / density)
        put("left", (bars?.left ?: 0) / density)
        put("typing", typing)
      })
    }
  }
}
