import Foundation

/// Layer 6, iOS. Talks to Layer 1 through JSON-over-FFI.
/// Does not link Mojo. Camera scope exists only on this layer.
enum CameraAdapter {
    static func openEnvelope(id: String, capability: String) -> String {
        let payload: [String: Any] = [
            "v": 1,
            "id": id,
            "layer": "adapter",
            "op": "peripheral.open",
            "capability": capability,
            "payload": ["device": "camera"],
        ]
        let data = try! JSONSerialization.data(withJSONObject: payload, options: [])
        return String(data: data, encoding: .utf8)!
    }
}
