package dev.freelink.freelink

import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {
    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        val cipher = AndroidCredentialCipher()
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "dev.freelink/credentials")
            .setMethodCallHandler { call, result ->
                if (call.method != "encrypt" && call.method != "decrypt") {
                    result.notImplemented()
                    return@setMethodCallHandler
                }
                val args = call.arguments as? Map<*, *>
                val version = args?.get("version")
                val identity = args?.get("key") as? ByteArray
                val bytes = args?.get("bytes") as? ByteArray
                if (version != 1 || identity == null || identity.size != 32 || bytes == null) {
                    result.error("invalid_input", null, null)
                    return@setMethodCallHandler
                }
                try {
                    val output = if (call.method == "encrypt") {
                        cipher.encrypt(identity, bytes)
                    } else {
                        cipher.decrypt(identity, bytes)
                    }
                    result.success(output)
                } catch (_: Exception) {
                    result.error("unavailable", null, null)
                }
            }
    }
}
