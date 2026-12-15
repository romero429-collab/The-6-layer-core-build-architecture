//! Single-authority kernel. Outer layers speak JSON. They do not hold state.

mod canonical;
mod ffi;
mod hashutil;
mod kernel;

pub use hashutil::hash_strings;
pub use kernel::{mojo_linked, Kernel, Layer, DEMO_SEED};
