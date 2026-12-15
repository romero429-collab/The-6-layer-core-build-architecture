package layer6

import org.json.JSONObject

/** Layer 6, Android. JSON-over-FFI into Layer 1. Never links Mojo. */
object CameraAdapter {
    fun openEnvelope(id: String, capability: String): String {
        val body = JSONObject()
            .put("v", 1)
            .put("id", id)
            .put("layer", "adapter")
            .put("op", "peripheral.open")
            .put("capability", capability)
            .put("payload", JSONObject().put("device", "camera"))
        return body.toString()
    }
}
