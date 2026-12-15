Pod::Spec.new do |s|
  s.name           = 'CoreBuildBridge'
  s.version        = '0.1.0'
  s.summary        = 'Layer 6 adapter. Presents a boot token. Does not mint one.'
  s.homepage       = 'https://github.com/romero429-collab/The-6-layer-core-build-architecture'
  s.license        = 'MIT'
  s.author         = 'romero429-collab'
  s.platforms      = { :ios => '16.0' }
  s.source         = { :git => 'https://github.com/romero429-collab/The-6-layer-core-build-architecture.git' }
  s.source_files   = '**/*.{h,m,swift}'
  s.vendored_frameworks = 'Frameworks/CoreBuildKernel.xcframework'
  # The static archive exports C symbols Swift does not call by name.
  # -force_load keeps core_build_plugin_handshake and core_mcp_dispatch.
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    'OTHER_LDFLAGS' => '$(inherited) -ObjC'
  }
  s.user_target_xcconfig = {
    'OTHER_LDFLAGS' => '$(inherited) -force_load "${PODS_XCFRAMEWORKS_BUILD_DIR}/CoreBuildBridge/CoreBuildKernel.xcframework/ios-arm64/libCoreBuildKernel.a"'
  }
  s.dependency 'ExpoModulesCore'
end
