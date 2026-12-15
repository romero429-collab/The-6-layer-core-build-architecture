import ExpoModulesCore
import Foundation
import os

// Layer 6. Forwards thermal state and free memory. Does not hold the kernel.
// core_mcp_dispatch is the outer door. The boot token is not an origin code.
// Declared by operator/include/operator_abi.h and bridge/kernel.h.
@_silgen_name("core_mcp_dispatch")
func core_mcp_dispatch(_ token: UnsafePointer<CChar>?, _ jsonrpc: UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?
@_silgen_name("core_mcp_free_string")
func core_mcp_free_string(_ ptr: UnsafeMutablePointer<CChar>?)
@_silgen_name("core_build_plugin_handshake")
func core_build_plugin_handshake() -> Int64
@_silgen_name("core_build_update_device_pressure")
func core_build_update_device_pressure(_ thermal: UInt8, _ availableMb: UInt32)

public class CoreBuildBridgeModule: Module {
  public func definition() -> ModuleDefinition {
    Name("CoreBuildBridge")

    OnCreate {
      self.pushDevicePressure()
    }

    AsyncFunction("dispatchMcp") { (bootToken: String, jsonRpc: String) -> String in
      self.pushDevicePressure()
      return bootToken.withCString { token in
        jsonRpc.withCString { rpc in
          guard let raw = core_mcp_dispatch(token, rpc) else {
            return "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32603,\"message\":\"null FFI pointer\"},\"id\":null}"
          }
          defer { core_mcp_free_string(raw) }
          return String(cString: raw)
        }
      }
    }

    Function("pluginHandshake") { () -> Int64 in
      core_build_plugin_handshake()
    }
  }

  private func pushDevicePressure() {
    let thermal: UInt8
    switch ProcessInfo.processInfo.thermalState {
    case .nominal: thermal = 0
    case .fair: thermal = 1
    case .serious: thermal = 2
    case .critical: thermal = 3
    @unknown default: thermal = 1
    }
    let availMb = UInt32(os_proc_available_memory() / (1024 * 1024))
    core_build_update_device_pressure(thermal, availMb)
  }
}
