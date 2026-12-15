//! Single-authority kernel. Outer layers speak JSON. They do not hold state.

mod canonical;
mod ffi;
mod hashutil;
mod kernel;

pub use kernel::{Kernel, Layer, DEMO_SEED};
