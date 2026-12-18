#[cfg(feature = "unsafe-witness-from-files")]
use std::path::Path;

#[cfg(feature = "unsafe-witness-from-files")]
use lbc_common::string::{path_as_null_terminated_string, strip_dat_extension};
use lbc_types::{
    ffi,
    native::{CircuitWitnessInput, Error, Witness},
};

use crate::ffi::transfer_generate_witness;
#[cfg(feature = "unsafe-witness-from-files")]
use crate::ffi::transfer_generate_witness_from_files;

lbc_common::circuit_artifacts!("transfer");

pub struct TransferCircuit;
pub type TransferWitnessInput<'dat> = CircuitWitnessInput<'dat, TransferCircuit>;

#[cfg(feature = "embedded")]
// SAFETY: `CIRCUIT` is this circuit's data, from the bundle that the crate is
// built with.
unsafe impl<'dat> lbc_types::native::EmbeddedCircuit<'dat> for TransferCircuit {
    const DAT: &'dat [u8] = artifacts::CIRCUIT;
}

pub fn generate_witness(input: &TransferWitnessInput) -> Result<Witness, Error> {
    let ffi_input_guard = input.as_ffi();
    let ffi_input = ffi_input_guard.as_ref();

    let mut ffi_output_bytes = ffi::Bytes::null();

    // SAFETY: ffi_input is a valid pointer to this circuit's data, as
    // `CircuitWitnessInput` requires, and ffi_output_bytes is a locally initialized
    // null Bytes.
    let status = unsafe {
        transfer_generate_witness(std::ptr::from_ref(ffi_input), &raw mut ffi_output_bytes)
    };

    status.try_into().map(|()| Witness::from(ffi_output_bytes))
}

/// Generates a witness from local files.
///
/// # Arguments
///
/// - `dat`: the path of the circuit's `.dat` file.
/// - `inputs`: the path of the circuit inputs, as JSON.
/// - `output`: the path that the witness is written to.
///
/// # Errors
///
/// - [`Error::InvalidInput`] if a path isn't valid UTF-8 or contains a NUL
///   byte.
/// - Any error that circom's entry point reports, e.g. for invalid inputs.
///
/// # Safety
///
/// The caller must ensure that:
///
/// - `dat` is the unmodified `witness_generator.dat` of this circuit, from the
///   bundle that this crate was built with.
/// - `output` can be opened for writing, e.g. its directory exists.
///
/// The files aren't validated, so anything else is undefined behaviour,
/// typically a crash of the process.
#[cfg(feature = "unsafe-witness-from-files")]
pub unsafe fn generate_witness_from_files(
    dat: &Path,
    inputs: &Path,
    output: &Path,
) -> Result<(), Error> {
    let c_dat = path_as_null_terminated_string(&strip_dat_extension(dat))?;
    let c_inputs = path_as_null_terminated_string(inputs)?;
    let c_output = path_as_null_terminated_string(output)?;

    // SAFETY: c_dat, c_inputs, and c_output are valid null-terminated C strings for
    // the duration of the call.
    unsafe {
        transfer_generate_witness_from_files(c_dat.as_ptr(), c_inputs.as_ptr(), c_output.as_ptr())
    }
    .try_into()
}

#[cfg(any(test, feature = "test-inputs"))]
pub const SAMPLE_INPUTS: &str = include_str!("../sample.input.json");

#[cfg(all(test, feature = "embedded"))]
mod tests {
    use super::{SAMPLE_INPUTS, TransferWitnessInput, generate_witness};

    #[test]
    fn test_generate_witness_invalid_json_returns_err() {
        let input = TransferWitnessInput::embedded("{".to_owned()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_missing_inputs_returns_err() {
        let input = TransferWitnessInput::embedded("{}".to_owned()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_constraint_violation_returns_err() {
        let mut inputs: serde_json::Value = serde_json::from_str(SAMPLE_INPUTS).unwrap();
        inputs["tx_cm_root"] = serde_json::json!("1");
        let input =
            TransferWitnessInput::embedded(serde_json::to_string(&inputs).unwrap()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_other_staking_key_returns_err() {
        // The staking key is a field of the input note: another one gives another
        // commitment, outside `tx_cm_root`.
        let mut inputs: serde_json::Value = serde_json::from_str(SAMPLE_INPUTS).unwrap();
        inputs["inputs_stake_pk"][0] = serde_json::json!("1");
        let input =
            TransferWitnessInput::embedded(serde_json::to_string(&inputs).unwrap()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_same_note_in_two_inputs_returns_err() {
        // Input 0 consumes the note of input 1 again. The inputs still cover the
        // outputs, so the note would be counted twice.
        let mut inputs: serde_json::Value = serde_json::from_str(SAMPLE_INPUTS).unwrap();
        for field in [
            "inputs_spending_sk",
            "inputs_stake_pk",
            "inputs_nonce",
            "inputs_value",
            "inputs_selectors",
            "inputs_path",
        ] {
            inputs[field][0] = inputs[field][1].clone();
        }
        let input =
            TransferWitnessInput::embedded(serde_json::to_string(&inputs).unwrap()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness() {
        let input = TransferWitnessInput::embedded(SAMPLE_INPUTS.to_owned()).unwrap();
        assert!(generate_witness(&input).is_ok());
    }
}

#[cfg(all(test, feature = "paths"))]
mod paths_tests {
    use super::{SAMPLE_INPUTS, TransferWitnessInput, artifacts, generate_witness};

    #[test]
    fn test_generate_witness_with_dat_from_path() {
        let dat = std::fs::read(&*artifacts::CIRCUIT_PATH).unwrap();
        // SAFETY: `CIRCUIT_PATH` is this circuit's data, from the bundle that the crate
        // is built with.
        let input = unsafe { TransferWitnessInput::new(&dat, SAMPLE_INPUTS.to_owned()) }.unwrap();
        assert!(generate_witness(&input).is_ok());
    }
}

#[cfg(all(test, feature = "embedded", feature = "unsafe-witness-from-files"))]
mod witness_from_files_tests {
    use super::{
        SAMPLE_INPUTS, TransferWitnessInput, generate_witness, generate_witness_from_files,
    };

    #[test]
    fn test_generate_witness_from_files_matches_generate_witness() {
        let output = std::env::temp_dir().join("transfer_test_witness.wtns");
        // Write the embedded inputs to a file, so the test also runs on a machine other
        // than the one that built it.
        let inputs = lbc_common::test_utils::temp_file(SAMPLE_INPUTS);
        let input = TransferWitnessInput::embedded(SAMPLE_INPUTS.to_owned()).unwrap();
        let expected = generate_witness(&input).unwrap();

        // With and without the `.dat` extension.
        for dat in [
            "transfer/witness_generator.dat",
            "transfer/witness_generator",
        ] {
            let dat = lbc_common::lbc_root_dir!().join(dat);
            // Remove the previous witness, so the assert can't read it.
            if output.exists() {
                std::fs::remove_file(&output).unwrap();
            }
            // SAFETY: `dat` is this circuit's data, from the bundle that the crate is
            // built with, and `output` is in the temp directory, which exists.
            unsafe { generate_witness_from_files(&dat, inputs.path(), &output) }.unwrap();
            assert_eq!(std::fs::read(&output).unwrap(), expected.as_ref().as_ref());
        }
    }
}
