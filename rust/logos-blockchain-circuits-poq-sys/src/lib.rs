mod ffi;
pub mod native;

#[cfg(feature = "unsafe-witness-from-files")]
pub use native::generate_witness_from_files;
pub use native::{PoqWitnessInput, artifacts, generate_witness};
