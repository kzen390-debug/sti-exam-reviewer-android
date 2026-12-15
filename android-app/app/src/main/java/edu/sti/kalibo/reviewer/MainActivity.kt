package edu.sti.kalibo.reviewer

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.PlaybackParams
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.OpenableColumns
import android.provider.Settings
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.speech.tts.Voice
import android.webkit.JavascriptInterface
import android.webkit.MimeTypeMap
import android.webkit.WebChromeClient
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.Inet4Address
import java.net.NetworkInterface
import java.net.URL
import java.util.Locale
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity(), TextToSpeech.OnInitListener {
    companion object {
        private const val REQ_IMPORT_FILE = 4102
        private val DEFAULT_COURSES = listOf(
            "Engineering Economics",
            "Mixed Signals & Sensors",
            "Logic Circuits & Design",
            "Data & Digital Comms",
            "Computer Systems Arch",
            "Feedback & Control"
        )
        private val AUDIO_EXTS = setOf("mp3", "m4a", "wav", "ogg", "aac", "flac")
    }

    private lateinit var webView: WebView
    private val executor = Executors.newSingleThreadExecutor()
    private val mainHandler = Handler(Looper.getMainLooper())
    private var tts: TextToSpeech? = null
    private var ttsReady = false
    private var mediaPlayer: MediaPlayer? = null
    private var activeStudioId: String? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private var sleepTimerRunnable: Runnable? = null
    @Volatile
    private var pendingImportRelPath: String = ""

    private val progressRunnable = object : Runnable {
        override fun run() {
            val mp = mediaPlayer
            if (mp != null) {
                try {
                    if (mp.isPlaying) {
                        val pos = mp.currentPosition
                        val dur = mp.duration.coerceAtLeast(1)
                        evalJs("window.onAudioProgress && window.onAudioProgress($pos, $dur);")
                        mainHandler.postDelayed(this, 400L)
                    }
                } catch (_: Exception) {}
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        ensureDefaultCourseFolders()
        tts = TextToSpeech(this, this)
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "STIReviewer::AudiobookLock")

        webView = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.allowFileAccess = true
            settings.cacheMode = WebSettings.LOAD_DEFAULT
            webViewClient = WebViewClient()
            webChromeClient = WebChromeClient()
            addJavascriptInterface(AndroidBridge(), "AndroidBridge")
            loadUrl("file:///android_asset/index.html")
        }
        setContentView(webView)
    }

    private fun getCoursesRoot(): File {
        return File(filesDir, "courses").apply { if (!exists()) mkdirs() }
    }

    private fun ensureDefaultCourseFolders() {
        try {
            val root = getCoursesRoot()
            for (course in DEFAULT_COURSES) {
                val dir = File(root, course)
                if (!dir.exists()) dir.mkdirs()
            }
        } catch (_: Exception) {}
    }

    private fun sanitizeName(raw: String): String {
        return raw.trim()
            .replace(Regex("[/\\\\:*?\"<>|\\r\\n]"), "_")
            .replace(Regex("^\\.+"), "")
            .take(80)
    }

    private fun resolveSafePath(relPath: String): File? {
        return try {
            val root = getCoursesRoot().canonicalFile
            val clean = relPath.trim().trimStart('/')
            val target = if (clean.isEmpty()) root else File(root, clean).canonicalFile
            if (target == root || target.path.startsWith(root.path + File.separator)) {
                target
            } else {
                null
            }
        } catch (_: Exception) {
            null
        }
    }

    private fun toRelativePath(file: File): String {
        val rootPath = getCoursesRoot().canonicalPath
        val filePath = file.canonicalPath
        if (filePath == rootPath) return ""
        return filePath.removePrefix(rootPath + File.separator).replace(File.separatorChar, '/')
    }

    private fun queryDisplayName(uri: Uri): String {
        try {
            contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) {
                        val name = c.getString(idx)
                        if (!name.isNullOrBlank()) return sanitizeName(name)
                    }
                }
            }
        } catch (_: Exception) {}
        return "imported_${System.currentTimeMillis()}"
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == REQ_IMPORT_FILE && resultCode == Activity.RESULT_OK) {
            val uri = data?.data ?: return
            val targetRel = pendingImportRelPath
            executor.execute {
                try {
                    val dir = resolveSafePath(targetRel) ?: getCoursesRoot()
                    if (!dir.exists()) dir.mkdirs()
                    var name = queryDisplayName(uri)
                    if (name.isBlank()) name = "file_${System.currentTimeMillis()}"
                    var dest = File(dir, name)
                    if (dest.exists()) {
                        val dot = name.lastIndexOf('.')
                        val base = if (dot > 0) name.substring(0, dot) else name
                        val ext = if (dot > 0) name.substring(dot) else ""
                        dest = File(dir, "${base}_${System.currentTimeMillis() % 10000}$ext")
                    }
                    contentResolver.openInputStream(uri)?.use { input ->
                        FileOutputStream(dest).use { output ->
                            input.copyTo(output, 16384)
                        }
                    }
                    val savedRel = toRelativePath(dest)
                    val payload = JSONObject()
                        .put("ok", true)
                        .put("folder", targetRel)
                        .put("relPath", savedRel)
                        .put("name", dest.name)
                    evalJs("window.onFsImported && window.onFsImported(${JSONObject.quote(payload.toString())});")
                } catch (e: Exception) {
                    val payload = JSONObject()
                        .put("ok", false)
                        .put("error", e.message ?: "Import failed")
                    evalJs("window.onFsImported && window.onFsImported(${JSONObject.quote(payload.toString())});")
                }
            }
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            tts?.language = Locale.US
            selectBestHumanTtsVoice()
            tts?.setPitch(0.98f)
            tts?.setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build()
            )
            tts?.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
                override fun onStart(utteranceId: String?) {
                    evalJs("window.onAudioChunkStart && window.onAudioChunkStart(${JSONObject.quote(utteranceId ?: "")});")
                }

                override fun onDone(utteranceId: String?) {
                    evalJs("window.onAudioChunkDone && window.onAudioChunkDone(${JSONObject.quote(utteranceId ?: "")});")
                }

                @Deprecated("Deprecated in Java")
                override fun onError(utteranceId: String?) {
                    evalJs("window.onAudioChunkError && window.onAudioChunkError(${JSONObject.quote(utteranceId ?: "")});")
                }
            })
            ttsReady = true
            evalJs("window.onTtsReady && window.onTtsReady(true);")
        }
    }

    private fun selectBestHumanTtsVoice() {
        try {
            val voices = tts?.voices ?: return
            val englishVoices = voices.filter {
                it.locale.language.equals("en", ignoreCase = true) &&
                    !it.isNetworkConnectionRequired
            }
            val preferred = englishVoices
                .sortedWith(
                    compareByDescending<Voice> { it.locale == Locale.US }
                        .thenByDescending { it.name.contains("neural", ignoreCase = true) || it.name.contains("wavenet", ignoreCase = true) }
                        .thenByDescending { it.quality >= Voice.QUALITY_HIGH }
                        .thenByDescending { it.quality }
                        .thenBy { it.latency }
                )
                .firstOrNull()
            if (preferred != null) {
                tts?.voice = preferred
            }
        } catch (_: Exception) {}
    }

    private fun stopProgressTicker() {
        mainHandler.removeCallbacks(progressRunnable)
    }

    private fun releaseMediaPlayer() {
        stopProgressTicker()
        try {
            mediaPlayer?.stop()
        } catch (_: Exception) {}
        try {
            mediaPlayer?.release()
        } catch (_: Exception) {}
        mediaPlayer = null
        activeStudioId = null
    }

    private fun acquireAudioLock() {
        try {
            if (wakeLock?.isHeld == false) {
                wakeLock?.acquire(90 * 60 * 1000L)
            }
        } catch (_: Exception) {}
    }

    private fun releaseAudioLock() {
        try {
            if (wakeLock?.isHeld == true) {
                wakeLock?.release()
            }
        } catch (_: Exception) {}
    }

    private fun cancelSleepTimer() {
        sleepTimerRunnable?.let { mainHandler.removeCallbacks(it) }
        sleepTimerRunnable = null
    }

    override fun onDestroy() {
        cancelSleepTimer()
        releaseMediaPlayer()
        releaseAudioLock()
        tts?.stop()
        tts?.shutdown()
        RustBridge.stopWifiServer()
        executor.shutdownNow()
        super.onDestroy()
    }

    private fun getLocalWifiIp(): String {
        return try {
            val interfaces = NetworkInterface.getNetworkInterfaces()
            while (interfaces.hasMoreElements()) {
                val iface = interfaces.nextElement()
                if (!iface.isUp || iface.isLoopback) continue
                val addrs = iface.inetAddresses
                while (addrs.hasMoreElements()) {
                    val addr = addrs.nextElement()
                    if (addr is Inet4Address && !addr.isLoopbackAddress) {
                        val ip = addr.hostAddress ?: continue
                        if (ip.startsWith("192.168.") || ip.startsWith("10.") || ip.startsWith("172.")) {
                            return ip
                        }
                    }
                }
            }
            "127.0.0.1"
        } catch (_: Exception) {
            "127.0.0.1"
        }
    }

    private fun evalJs(script: String) {
        runOnUiThread { webView.evaluateJavascript(script, null) }
    }

    private fun startMediaPlayerPrepared(mp: MediaPlayer, trackKey: String, rate: Float): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            try {
                val params = mp.playbackParams ?: PlaybackParams()
                params.speed = rate.coerceIn(0.5f, 2.0f)
                mp.playbackParams = params
            } catch (_: Exception) {}
        }
        mp.setOnCompletionListener {
            stopProgressTicker()
            releaseMediaPlayer()
            evalJs("window.onStudioAudioDone && window.onStudioAudioDone(${JSONObject.quote(trackKey)});")
        }
        mediaPlayer = mp
        activeStudioId = trackKey
        acquireAudioLock()
        mp.start()
        val dur = mp.duration.coerceAtLeast(1)
        evalJs("window.onAudioProgress && window.onAudioProgress(0, $dur);")
        mainHandler.post(progressRunnable)
        return true
    }

    inner class AndroidBridge {
        @JavascriptInterface
        fun getHandouts(): String = RustBridge.getHandoutsJson()

        @JavascriptInterface
        fun getSchedule(): String = RustBridge.getScheduleJson()

        @JavascriptInterface
        fun getUpdaterConfig(): String = RustBridge.getUpdaterConfigJson()

        @JavascriptInterface
        fun getAppVersion(): String = JSONObject()
            .put("versionName", BuildConfig.VERSION_NAME)
            .put("versionCode", BuildConfig.VERSION_CODE)
            .put("packageId", BuildConfig.APPLICATION_ID)
            .toString()

        @JavascriptInterface
        fun generateQr(text: String): String = RustBridge.generateQrSvg(text)

        @JavascriptInterface
        fun fsList(relPath: String): String {
            return try {
                val dir = resolveSafePath(relPath) ?: return JSONObject().put("ok", false).put("error", "Invalid path").toString()
                if (!dir.exists() || !dir.isDirectory) {
                    return JSONObject().put("ok", false).put("error", "Folder not found").toString()
                }
                val children = (dir.listFiles() ?: emptyArray())
                    .sortedWith(compareByDescending<File> { it.isDirectory }.thenBy { it.name.lowercase(Locale.US) })
                val arr = JSONArray()
                for (f in children) {
                    val ext = if (f.isDirectory) "" else f.extension.lowercase(Locale.US)
                    val childCount = if (f.isDirectory) (f.listFiles()?.size ?: 0) else 0
                    arr.put(
                        JSONObject()
                            .put("name", f.name)
                            .put("relPath", toRelativePath(f))
                            .put("isDir", f.isDirectory)
                            .put("size", if (f.isDirectory) 0L else f.length())
                            .put("modified", f.lastModified())
                            .put("ext", ext)
                            .put("isAudio", !f.isDirectory && AUDIO_EXTS.contains(ext))
                            .put("childCount", childCount)
                    )
                }
                JSONObject()
                    .put("ok", true)
                    .put("path", toRelativePath(dir))
                    .put("items", arr)
                    .toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("error", e.message ?: "List failed").toString()
            }
        }

        @JavascriptInterface
        fun fsListAllAudio(): String {
            return try {
                val root = getCoursesRoot()
                val arr = JSONArray()
                fun walk(dir: File, topCourse: String) {
                    val list = dir.listFiles() ?: return
                    for (f in list.sortedBy { it.name.lowercase(Locale.US) }) {
                        if (f.isDirectory) {
                            val nextCourse = if (topCourse.isEmpty()) f.name else topCourse
                            walk(f, nextCourse)
                        } else {
                            val ext = f.extension.lowercase(Locale.US)
                            if (AUDIO_EXTS.contains(ext)) {
                                arr.put(
                                    JSONObject()
                                        .put("course", if (topCourse.isEmpty()) "General" else topCourse)
                                        .put("name", f.name)
                                        .put("relPath", toRelativePath(f))
                                        .put("size", f.length())
                                        .put("ext", ext)
                                )
                            }
                        }
                    }
                }
                walk(root, "")
                JSONObject().put("ok", true).put("items", arr).toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("items", JSONArray()).put("error", e.message ?: "Scan failed").toString()
            }
        }

        @JavascriptInterface
        fun fsCreateFolder(parentRelPath: String, name: String): String {
            return try {
                val safe = sanitizeName(name)
                if (safe.isBlank()) return JSONObject().put("ok", false).put("error", "Folder name required").toString()
                val parent = resolveSafePath(parentRelPath) ?: return JSONObject().put("ok", false).put("error", "Invalid path").toString()
                val newDir = File(parent, safe)
                val ok = if (newDir.exists()) newDir.isDirectory else newDir.mkdirs()
                JSONObject().put("ok", ok).put("relPath", toRelativePath(newDir)).put("name", safe).toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("error", e.message ?: "Create failed").toString()
            }
        }

        @JavascriptInterface
        fun fsWriteNote(parentRelPath: String, fileName: String, content: String): String {
            return try {
                var safe = sanitizeName(fileName)
                if (safe.isBlank()) return JSONObject().put("ok", false).put("error", "File name required").toString()
                if (!safe.contains('.')) safe += ".txt"
                val parent = resolveSafePath(parentRelPath) ?: return JSONObject().put("ok", false).put("error", "Invalid path").toString()
                if (!parent.exists()) parent.mkdirs()
                val target = File(parent, safe)
                target.writeText(content, Charsets.UTF_8)
                JSONObject().put("ok", true).put("relPath", toRelativePath(target)).put("name", target.name).toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("error", e.message ?: "Save failed").toString()
            }
        }

        @JavascriptInterface
        fun fsReadText(relPath: String): String {
            return try {
                val file = resolveSafePath(relPath) ?: return JSONObject().put("ok", false).put("error", "Invalid path").toString()
                if (!file.exists() || file.isDirectory) return JSONObject().put("ok", false).put("error", "File not found").toString()
                if (file.length() > 512 * 1024) return JSONObject().put("ok", false).put("error", "File too large to preview as text").toString()
                val text = file.readText(Charsets.UTF_8)
                JSONObject().put("ok", true).put("name", file.name).put("relPath", toRelativePath(file)).put("content", text).toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("error", e.message ?: "Read failed").toString()
            }
        }

        @JavascriptInterface
        fun fsDelete(relPath: String): String {
            return try {
                val clean = relPath.trim().trimStart('/')
                if (clean.isEmpty()) return JSONObject().put("ok", false).put("error", "Cannot delete root").toString()
                val target = resolveSafePath(clean) ?: return JSONObject().put("ok", false).put("error", "Invalid path").toString()
                val ok = target.deleteRecursively()
                JSONObject().put("ok", ok).toString()
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("error", e.message ?: "Delete failed").toString()
            }
        }

        @JavascriptInterface
        fun fsImportFile(targetFolderRelPath: String) {
            pendingImportRelPath = targetFolderRelPath
            runOnUiThread {
                try {
                    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                        addCategory(Intent.CATEGORY_OPENABLE)
                        type = "*/*"
                    }
                    @Suppress("DEPRECATION")
                    startActivityForResult(intent, REQ_IMPORT_FILE)
                } catch (e: Exception) {
                    val payload = JSONObject().put("ok", false).put("error", e.message ?: "Picker unavailable")
                    evalJs("window.onFsImported && window.onFsImported(${JSONObject.quote(payload.toString())});")
                }
            }
        }

        @JavascriptInterface
        fun fsOpenFile(relPath: String): Boolean {
            return try {
                val file = resolveSafePath(relPath) ?: return false
                if (!file.exists() || file.isDirectory) return false
                val ext = file.extension.lowercase(Locale.US)
                val mime = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "*/*"
                val uri = FileProvider.getUriForFile(this@MainActivity, "${BuildConfig.APPLICATION_ID}.fileprovider", file)
                runOnUiThread {
                    try {
                        val intent = Intent(Intent.ACTION_VIEW).apply {
                            setDataAndType(uri, mime)
                            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        }
                        startActivity(intent)
                    } catch (_: Exception) {}
                }
                true
            } catch (_: Exception) {
                false
            }
        }

        @JavascriptInterface
        fun hasStudioAudio(handoutId: String): Boolean {
            return try {
                val files = assets.list("audio") ?: emptyArray()
                files.contains("$handoutId.mp3")
            } catch (_: Exception) {
                false
            }
        }

        @JavascriptInterface
        fun playStudioAudio(handoutId: String, rate: Float): Boolean {
            return try {
                tts?.stop()
                releaseMediaPlayer()
                val afd = assets.openFd("audio/$handoutId.mp3")
                val mp = MediaPlayer()
                mp.setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                        .build()
                )
                mp.setDataSource(afd.fileDescriptor, afd.startOffset, afd.length)
                afd.close()
                mp.prepare()
                startMediaPlayerPrepared(mp, handoutId, rate)
            } catch (_: Exception) {
                releaseMediaPlayer()
                false
            }
        }

        @JavascriptInterface
        fun playLocalAudioFile(relPath: String, rate: Float): Boolean {
            return try {
                val file = resolveSafePath(relPath) ?: return false
                if (!file.exists() || file.isDirectory) return false
                tts?.stop()
                releaseMediaPlayer()
                val mp = MediaPlayer()
                mp.setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                        .build()
                )
                mp.setDataSource(file.absolutePath)
                mp.prepare()
                startMediaPlayerPrepared(mp, "file:$relPath", rate)
            } catch (_: Exception) {
                releaseMediaPlayer()
                false
            }
        }

        @JavascriptInterface
        fun pauseStudioAudio() {
            try {
                if (mediaPlayer?.isPlaying == true) {
                    mediaPlayer?.pause()
                    stopProgressTicker()
                }
            } catch (_: Exception) {}
        }

        @JavascriptInterface
        fun resumeStudioAudio(): Boolean {
            return try {
                val mp = mediaPlayer ?: return false
                acquireAudioLock()
                mp.start()
                mainHandler.post(progressRunnable)
                true
            } catch (_: Exception) {
                false
            }
        }

        @JavascriptInterface
        fun seekStudioAudio(posMs: Int) {
            try {
                val mp = mediaPlayer ?: return
                val clamped = posMs.coerceIn(0, mp.duration.coerceAtLeast(0))
                mp.seekTo(clamped)
                evalJs("window.onAudioProgress && window.onAudioProgress($clamped, ${mp.duration.coerceAtLeast(1)});")
            } catch (_: Exception) {}
        }

        @JavascriptInterface
        fun setStudioAudioSpeed(rate: Float) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                try {
                    val mp = mediaPlayer ?: return
                    val wasPlaying = mp.isPlaying
                    val params = mp.playbackParams ?: PlaybackParams()
                    params.speed = rate.coerceIn(0.5f, 2.0f)
                    mp.playbackParams = params
                    if (!wasPlaying && mp.isPlaying) {
                        mp.pause()
                    }
                } catch (_: Exception) {}
            }
        }

        @JavascriptInterface
        fun speakText(text: String, utteranceId: String, rate: Float): Boolean {
            if (!ttsReady) return false
            releaseMediaPlayer()
            acquireAudioLock()
            tts?.setSpeechRate(rate.coerceIn(0.5f, 2.0f))
            val res = tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, utteranceId)
            return res == TextToSpeech.SUCCESS
        }

        @JavascriptInterface
        fun stopSpeaking() {
            cancelSleepTimer()
            releaseMediaPlayer()
            tts?.stop()
            releaseAudioLock()
        }

        @JavascriptInterface
        fun setSleepTimer(minutes: Int) {
            cancelSleepTimer()
            if (minutes <= 0) return
            val runnable = Runnable {
                releaseMediaPlayer()
                tts?.stop()
                releaseAudioLock()
                evalJs("window.onSleepTimerExpired && window.onSleepTimerExpired();")
            }
            sleepTimerRunnable = runnable
            mainHandler.postDelayed(runnable, minutes * 60 * 1000L)
        }

        @JavascriptInterface
        fun startWifiShare(brandJson: String): String {
            val port = 8765
            val ok = RustBridge.startWifiServer(port, applicationInfo.sourceDir, brandJson)
            val ip = getLocalWifiIp()
            val url = "http://$ip:$port"
            val qrSvg = if (ok) RustBridge.generateQrSvg(url) else ""
            return JSONObject()
                .put("running", ok)
                .put("ip", ip)
                .put("port", port)
                .put("url", url)
                .put("qrSvg", qrSvg)
                .toString()
        }

        @JavascriptInterface
        fun stopWifiShare(): String {
            RustBridge.stopWifiServer()
            return JSONObject().put("running", false).toString()
        }

        @JavascriptInterface
        fun checkUpdate(workerUrl: String) {
            executor.execute {
                try {
                    val conn = (URL(workerUrl).openConnection() as HttpURLConnection).apply {
                        requestMethod = "GET"
                        connectTimeout = 8000
                        readTimeout = 8000
                        setRequestProperty("Accept", "application/json")
                    }
                    val code = conn.responseCode
                    val stream = if (code in 200..299) conn.inputStream else conn.errorStream
                    val body = stream?.bufferedReader()?.use { it.readText() } ?: "{}"
                    val payload = JSONObject().put("ok", code in 200..299).put("status", code).put("body", body)
                    evalJs("window.onUpdateCheckResult && window.onUpdateCheckResult(${JSONObject.quote(payload.toString())});")
                } catch (e: Exception) {
                    val err = JSONObject().put("ok", false).put("error", e.message ?: "Network error")
                    evalJs("window.onUpdateCheckResult && window.onUpdateCheckResult(${JSONObject.quote(err.toString())});")
                }
            }
        }

        @JavascriptInterface
        fun downloadAndInstallApk(apkUrl: String) {
            executor.execute {
                try {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
                        runOnUiThread {
                            startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName")))
                        }
                        evalJs("window.onUpdateDownloadStatus && window.onUpdateDownloadStatus('Enable Install Unknown Apps, then tap Install Update again.');")
                        return@execute
                    }
                    val updatesDir = File(cacheDir, "updates").apply { mkdirs() }
                    val apkFile = File(updatesDir, "update.apk")
                    val conn = (URL(apkUrl).openConnection() as HttpURLConnection).apply {
                        instanceFollowRedirects = true
                        connectTimeout = 15000
                        readTimeout = 30000
                    }
                    val total = conn.contentLengthLong.coerceAtLeast(1L)
                    conn.inputStream.use { input ->
                        FileOutputStream(apkFile).use { output ->
                            val buf = ByteArray(16384)
                            var downloaded = 0L
                            var lastPct = -1
                            while (true) {
                                val read = input.read(buf)
                                if (read <= 0) break
                                output.write(buf, 0, read)
                                downloaded += read
                                val pct = ((downloaded * 100) / total).toInt().coerceIn(0, 100)
                                if (pct != lastPct && (pct % 5 == 0 || pct == 100)) {
                                    lastPct = pct
                                    evalJs("window.onUpdateDownloadStatus && window.onUpdateDownloadStatus('Downloading update: $pct%');")
                                }
                            }
                        }
                    }
                    val apkUri = FileProvider.getUriForFile(this@MainActivity, "${BuildConfig.APPLICATION_ID}.fileprovider", apkFile)
                    runOnUiThread {
                        val installIntent = Intent(Intent.ACTION_VIEW).apply {
                            setDataAndType(apkUri, "application/vnd.android.package-archive")
                            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        }
                        startActivity(installIntent)
                    }
                    evalJs("window.onUpdateDownloadStatus && window.onUpdateDownloadStatus('Installer opened — same signing key ensures seamless upgrade!');")
                } catch (e: Exception) {
                    val msg = (e.message ?: "Download failed").replace("'", "")
                    evalJs("window.onUpdateDownloadStatus && window.onUpdateDownloadStatus('Error: $msg');")
                }
            }
        }
    }
}
