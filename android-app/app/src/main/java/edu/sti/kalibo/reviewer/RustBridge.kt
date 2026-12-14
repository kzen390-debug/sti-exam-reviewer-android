package edu.sti.kalibo.reviewer

object RustBridge {
    init {
        System.loadLibrary("reviewer_core")
    }

    external fun getHandoutsJson(): String
    external fun getScheduleJson(): String
    external fun getUpdaterConfigJson(): String
    external fun generateQrSvg(text: String): String
    external fun startWifiServer(port: Int, apkPath: String, brandJson: String): Boolean
    external fun stopWifiServer()
}
