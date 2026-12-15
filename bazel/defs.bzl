"""One ruleset for the core build. Not a second runtime plugin.

Layer 1 is //core:kernel. This macro does not pass Layer 2 into that
crate's deps: mojo_shared_library provides CcInfo, not a Rust crate.
The host links the two artifacts. Layer 1 still decides the route.
"""

load("//bazel:mojo_gate.bzl", "mojo_compute_layer")

def core_build_kernel(
        name,
        mojo_srcs,
        stub_hdrs,
        stub_srcs,
        bridge_hdrs,
        mojo_deps = [],
        visibility = ["//visibility:public"]):
    """Layer 2 gate plus the Layer 3 header the adapter includes.

    Args:
        name: Prefix for the generated targets.
        mojo_srcs: Plugin sources compiled on desktop and server.
        stub_hdrs: C header of the mobile stub.
        stub_srcs: C stub used on iOS and Android.
        bridge_hdrs: JSON-over-FFI headers. Not generated, not a second schema.
        mojo_deps: Mojo deps of the desktop library.
        visibility: Visibility of the public targets.
    """
    mojo_compute_layer(
        name = name + "_layer2",
        mojo_srcs = mojo_srcs,
        stub_hdrs = stub_hdrs,
        stub_srcs = stub_srcs,
        deps = mojo_deps,
        visibility = visibility,
    )

    native.filegroup(
        name = name + "_bridge",
        srcs = bridge_hdrs,
        visibility = visibility,
    )
