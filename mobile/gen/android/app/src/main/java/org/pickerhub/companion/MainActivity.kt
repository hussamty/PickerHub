package org.pickerhub.companion

import android.content.res.Configuration
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var page: WebView? = null

  // Android can put a new activity in this one's place while the app runs. Tauri's own way back stays with the first.
  override val handleBackNavigation: Boolean = true

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // The page is drawn under the system bars and keeps clear of them itself (PhonePlugin.edges). The keyboard
    // takes its height from the page instead, so the field being typed in is never under it.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      view.setPadding(0, 0, 0, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
      insets
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    page = webView
  }

  /** Back from the first page leaves the app open behind the home screen, as Android does by itself since version 12.
   *  Older ones would end it, and the next start would have lost its place. */
  @Deprecated("Deprecated in Java")
  override fun onBackPressed() {
    @Suppress("DEPRECATION")
    if (onBackPressedDispatcher.hasEnabledCallbacks()) super.onBackPressed() else moveTaskToBack(true)
  }

  /** The page goes with its activity. Left alone it would run on, out of sight, beside the one that takes its place. */
  override fun onDestroy() {
    super.onDestroy()
    page?.destroy()
    page = null
  }

  /** The app stays as it is while the phone's settings change (android:configChanges), so the page is told the size of
   *  text the user has chosen, which it would otherwise read only at the start. */
  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    page?.settings?.textZoom = Math.round(newConfig.fontScale * 100)
  }
}
