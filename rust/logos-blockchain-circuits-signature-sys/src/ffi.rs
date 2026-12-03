use lbc_types::ffi::{Bytes, Status, WitnessInput};

unsafe extern "C" {
    pub fn signature_generate_witness(input: *const WitnessInput, output: *mut Bytes) -> Status;
}
