package expo.modules.corebuild

import android.app.ActivityManager
import android.content.Context
import android.os.Build
import android.os.PowerManager
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

/** Layer 6. Loads libcore_build_kernel.so. Does not mint a capability. */
class CoreBuildBridgeModule : Module() {
  companion object {
    init {
      System.loadLibrary("core_build_kernel")
    }
  }

  private external fun nativeMcpDispatch(bootToken: String, jsonRpc: String): String
  private external fun nativePluginHandshake(): Long
  private external fun nativeUpdateDevicePressure(thermalLevel: Int, availableMb: Int)

  override fun definition() = ModuleDefinition {
    Name("CoreBuildBridge")

    AsyncFunction("dispatchMcp") { bootToken: String, jsonRpc: String ->
      pushDevicePressure()
      nativeMcpDispatch(bootToken, jsonRpc)
    }

    Function("pluginHandshake") {
      nativePluginHandshake()
    }
  }

  private fun pushDevicePressure() {
    val ctx = appContext.reactContext ?: return
    val am = ctx.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
    val memInfo = ActivityManager.MemoryInfo()
    am?.getMemoryInfo(memInfo)
    val availMb = (memInfo.availMem / (1024L * 1024L)).toInt().coerceAtLeast(0)
    val thermal = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      val pm = ctx.getSystemService(Context.POWER_SERVICE) as? PowerManager
      when (pm?.currentThermalStatus) {
        PowerManager.THERMAL_STATUS_NONE, PowerManager.THERMAL_STATUS_LIGHT -> 0
        PowerManager.THERMAL_STATUS_MODERATE -> 1
        PowerManager.THERMAL_STATUS_SEVERE -> 2
        else -> 3
      }
    } else {
      0
    }
    nativeUpdateDevicePressure(thermal, availMb)
  }
}
