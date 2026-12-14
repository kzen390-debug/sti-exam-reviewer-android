package edu.sti.kalibo.reviewer

import android.annotation.SuppressLint
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.Inet4Address
import java.net.NetworkInterface
import java.net.URL
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity() {
    private lateinit var webView: WebView
    private val executor = Executors.newSingleThreadExecutor()

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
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

    override fun onDestroy() {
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
