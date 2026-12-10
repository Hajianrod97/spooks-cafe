package dev.lofifocus.app

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // Back with nothing left to close: Tauri's fallbacks (AppPlugin and the generated WryActivity)
  // call this, and the default finishes the activity, which ends Tauri's process. Go to the
  // background instead, like Home, so the cafe is still there when reopened. While a dialog or
  // menu is open the page's own back listener handles the press, and this isn't reached.
  @Suppress("OVERRIDE_DEPRECATION") // deprecated for the system's own calls; Tauri still calls it
  override fun onBackPressed() {
    moveTaskToBack(true)
  }
}
