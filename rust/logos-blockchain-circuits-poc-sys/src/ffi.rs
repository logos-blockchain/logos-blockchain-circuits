use lbc_types::ffi::{Bytes, Status, WitnessInput};

unsafe extern "C" {
    pub fn poc_generate_witness(input: *const WitnessInput, output: *mut Bytes) -> Status;
}
