package org.pickerhub.companion

import android.app.Activity
import android.content.Intent
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.IOException
import java.net.URL
import javax.net.ssl.HttpsURLConnection
import kotlin.concurrent.thread

@InvokeArg
class AddressArgs {
  lateinit var url: String
}

@InvokeArg
class FetchArgs {
  lateinit var url: String
  lateinit var name: String
  var size: Long = 0
  lateinit var progress: Channel
}

@InvokeArg
class InstallArgs {
  lateinit var name: String
  lateinit var version: String
}

/** Something other than the network was in the way: `why` is the word the Rust side knows it by. */
private class Refused(val why: String, message: String) : Exception(message)

/** A newer version of this app: read about, fetched, and handed to Android (mobile/src/update.rs). The only part of
 *  the app that uses the network, and only after the user pressed the button that says so. */
@TauriPlugin
class UpdatePlugin(private var activity: Activity) : Plugin(activity) {
  /** The activity on screen now: Android may have replaced the one this plugin was made with. */
  override fun onResume(activity: AppCompatActivity) {
    this.activity = activity
  }

  /** Kept in the cache, which Android may empty. Another app is let read a file here only to install it. */
  private val folder = File(activity.cacheDir, "updates")

  init {
    // What was fetched before the version now running was installed has done its work.
    val installed = activity.packageManager.getPackageInfo(activity.packageName, 0).lastUpdateTime
    folder.listFiles()?.filter { it.lastModified() < installed }?.forEach { it.delete() }
  }

  @Command
  fun text(invoke: Invoke) {
    val url = invoke.parseArgs(AddressArgs::class.java).url
    away(invoke) {
      val answer = connect(url)
      if (answer.contentLengthLong > LONGEST) throw IOException("too long: ${answer.contentLengthLong}")
      JSObject().apply { put("text", answer.inputStream.bufferedReader().use { it.readText() }) }
    }
  }

  @Command
  fun size(invoke: Invoke) {
    val url = invoke.parseArgs(AddressArgs::class.java).url
    away(invoke) {
      val size = connect(url, "HEAD").contentLengthLong
      if (size <= 0) throw IOException("no size")
      JSObject().apply { put("size", size) }
    }
  }

  /** Fetches the package, unless it is here already: installing it again after a refusal costs nothing. */
  @Command
  fun fetch(invoke: Invoke) {
    val args = invoke.parseArgs(FetchArgs::class.java)
    away(invoke) {
      val file = File(folder, args.name)
      if (file.length() != args.size) {
        folder.deleteRecursively()
        folder.mkdirs()
        // Android takes a copy of its own before it installs.
        if (folder.usableSpace < args.size * 3) throw Refused("space", "${folder.usableSpace} of ${args.size * 3}")
        val part = File(folder, "${args.name}.part")
        connect(args.url).inputStream.use { from ->
          part.outputStream().use { to ->
            val some = ByteArray(1 shl 16)
            var done = 0L
            var told = -1L
            while (true) {
              val read = from.read(some)
              if (read < 0) break
              to.write(some, 0, read)
              done += read
              if (done > args.size) throw IOException("longer than announced")
              val percent = done * 100 / args.size
              if (percent != told) {
                told = percent
                args.progress.send(JSObject().apply { put("done", done); put("total", args.size) })
              }
            }
            if (done != args.size) throw IOException("cut short at $done of ${args.size}")
          }
        }
        if (!part.renameTo(file)) throw IOException("not kept")
      } else {
        args.progress.send(JSObject().apply { put("done", args.size); put("total", args.size) })
      }
      null
    }
  }

  /** Opens Android's own screen, which asks before it installs, and asks once whether this app may install at all. It
   *  closes this app to put the new one in its place, so coming back here means nothing was installed. */
  @Command
  fun install(invoke: Invoke) {
    val args = invoke.parseArgs(InstallArgs::class.java)
    val file = File(folder, args.name)
    val found = activity.packageManager.getPackageArchiveInfo(file.path, 0)
    if (found?.packageName != activity.packageName || found?.versionName != args.version) {
      file.delete()
      invoke.reject("${found?.packageName} ${found?.versionName}", "package")
      return
    }
    @Suppress("DEPRECATION") // Its replacement ends without a way to open the new version.
    val open = Intent(Intent.ACTION_INSTALL_PACKAGE).apply {
      setDataAndType(FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file), "application/vnd.android.package-archive")
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    startActivityForResult(invoke, open, "back")
  }

  @ActivityCallback
  fun back(invoke: Invoke, @Suppress("UNUSED_PARAMETER") result: ActivityResult) {
    invoke.resolve()
  }

  /** A file of the project's releases, over TLS all the way: a redirect never leaves it. */
  private fun connect(url: String, method: String = "GET"): HttpsURLConnection {
    val connection = URL(url).openConnection() as HttpsURLConnection
    connection.requestMethod = method
    connection.connectTimeout = 15_000
    connection.readTimeout = 20_000
    connection.useCaches = false
    // As it is, or its size would not be the one announced.
    connection.setRequestProperty("Accept-Encoding", "identity")
    return when (val answer = connection.responseCode) {
      200 -> connection
      404 -> throw Refused("missing", url)
      else -> throw IOException("$answer from $url")
    }
  }

  /** Runs away from the interface's thread, where the network may not be used, and answers with what `work` gives. */
  private fun away(invoke: Invoke, work: () -> JSObject?) {
    thread {
      try {
        val answer = work()
        if (answer == null) invoke.resolve() else invoke.resolve(answer)
      } catch (e: Refused) {
        invoke.reject(e.message, e.why)
      } catch (e: Exception) {
        invoke.reject(e.toString(), "offline")
      }
    }
  }

  private companion object {
    const val LONGEST = 1L shl 20
  }
}
