"""Build-time gate for Layer 2.

Desktop and server compile the Mojo plugin. iOS and Android do not invoke
the Mojo compiler. The runtime handshake is a separate step: device, then
this plugin, then the Layer 3 bridge.
"""

load("@rules_cc//cc:defs.bzl", "cc_library")
load("@rules_mojo//mojo:mojo_shared_library.bzl", "mojo_shared_library")

def mojo_compute_layer(
        name,
        mojo_srcs,
        stub_hdrs,
        stub_srcs,
        deps = [],
        visibility = None):
    """One CcInfo target. The implementation behind it depends on the OS.

    mojo_library is not used here. It emits a .mojopkg, which is not CcInfo,
    so a cc_library cannot depend on it. mojo_shared_library is the linkable
    Layer 2 artifact.

    Args:
        name: Target Layer 1's host links beside the Rust core.
        mojo_srcs: One Mojo entry file. mojo_shared_library treats a single
            source as main.
        stub_hdrs: C header for the mobile stub.
        stub_srcs: C stub. It does not answer the probe.
        deps: Extra Mojo deps for the desktop library.
        visibility: Visibility of the selected target.
    """
    mojo_shared_library(
        name = name + "_mojo_impl",
        srcs = mojo_srcs,
        deps = deps,
        tags = ["manual"],
    )

    cc_library(
        name = name + "_mobile_stub",
        hdrs = stub_hdrs,
        srcs = stub_srcs,
        includes = ["operator/include"],
        linkstatic = True,
        visibility = ["//visibility:private"],
    )

    cc_library(
        name = name,
        hdrs = stub_hdrs,
        includes = ["operator/include"],
        deps = select({
            "@platforms//os:ios": [":" + name + "_mobile_stub"],
            "@platforms//os:android": [":" + name + "_mobile_stub"],
            "//conditions:default": [":" + name + "_mojo_impl"],
        }),
        visibility = visibility,
    )
