use std::path::Path;

use lbc_types::{
    ffi,
    native::{Error, Witness},
};

use crate::ffi::poq_generate_witness;

lbc_common::circuit_artifacts!("poq");

pub struct PoqDat;
impl<'dat> lbc_types::CircuitDat<'dat> for PoqDat {
    const DAT: &'dat [u8] = artifacts::CIRCUIT_DAT;
}

pub type PoqWitnessInput<'dat> = lbc_types::CircuitWitnessInput<'dat, PoqDat>;

pub fn generate_witness(input: &PoqWitnessInput) -> Result<Witness, Error> {
    let ffi_input_guard = input.as_ffi();
    let ffi_input = ffi_input_guard.as_ref();

    let mut ffi_output_bytes = ffi::Bytes::null();

    // SAFETY: ffi_input is a valid pointer and ffi_output_bytes is a locally
    // initialized null Bytes.
    let status =
        unsafe { poq_generate_witness(std::ptr::from_ref(ffi_input), &raw mut ffi_output_bytes) };

    status.try_into().map(|()| Witness::from(ffi_output_bytes))
}

/// Generates a witness from the JSON file `inputs`, and writes it to `output`.
///
/// `dat` is the path of the circuit's `.dat` file without its extension, e.g.
/// [`artifacts::CIRCUIT_DAT_PATH`] without `.dat`. The file must hold
/// [`artifacts::CIRCUIT_DAT`], the data that the witness generator was built
/// with, or the function returns [`Error::InvalidInput`].
///
/// `output` is written only if the witness is generated.
pub fn generate_witness_from_files(dat: &Path, inputs: &Path, output: &Path) -> Result<(), Error> {
    lbc_common::witness_files::generate_witness_from_files::<PoqDat>(
        dat,
        inputs,
        output,
        generate_witness,
    )
}

#[cfg(any(test, feature = "test-inputs"))]
pub const SAMPLE_INPUTS: &str = include_str!("../sample.input.json");

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, sync::LazyLock};

    use super::{
        Error, PoqWitnessInput, SAMPLE_INPUTS, generate_witness, generate_witness_from_files,
    };

    static LIB_DIR: LazyLock<PathBuf> = LazyLock::new(|| lbc_common::lbc_root_dir!().join("poq"));

    #[test]
    fn test_generate_witness_invalid_json_returns_err() {
        let input = PoqWitnessInput::new("{".to_owned()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_missing_inputs_returns_err() {
        let input = PoqWitnessInput::new("{}".to_owned()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness_constraint_violation_returns_err() {
        let mut inputs: serde_json::Value = serde_json::from_str(SAMPLE_INPUTS).unwrap();
        inputs["core_path_selectors"][0] = serde_json::json!("2");
        let input = PoqWitnessInput::new(serde_json::to_string(&inputs).unwrap()).unwrap();
        assert!(generate_witness(&input).is_err());
    }

    #[test]
    fn test_generate_witness() {
        let dat = LIB_DIR.join("witness_generator");
        let witness_output_path = std::env::temp_dir().join("poq_test_witness.wtns");
        // Write the embedded inputs to a file, so the test also runs on a machine other
        // than the one that built it.
        let inputs = lbc_common::test_utils::temp_file(SAMPLE_INPUTS);

        generate_witness_from_files(&dat, inputs.path(), &witness_output_path)
            .expect("generate_witness_from_files failed.");

        let input = PoqWitnessInput::new(SAMPLE_INPUTS.to_owned())
            .expect("Failed to construct the input for the witness generator.");
        let output = generate_witness(&input).expect("generate_witness failed.");

        let expected = std::fs::read(&witness_output_path).unwrap_or_else(|_| {
            panic!(
                "Failed to read the generated witness from {}.",
                witness_output_path.display()
            )
        });
        assert_eq!(output.as_ref().iter().as_slice(), expected.as_slice());
    }

    #[test]
    fn test_generate_witness_from_files_empty_dat_returns_err() {
        let dir = lbc_common::test_utils::temp_dir();
        let dat = dir.path().join("witness_generator");
        std::fs::write(dat.with_extension("dat"), []).unwrap();
        let inputs = lbc_common::test_utils::temp_file(SAMPLE_INPUTS);
        let output = dir.path().join("witness.wtns");

        let result = generate_witness_from_files(&dat, inputs.path(), &output);
        assert!(matches!(result, Err(Error::InvalidInput(_))), "{result:?}");
        assert!(!output.exists());
    }

    #[test]
    fn test_generate_witness_from_files_unwritable_output_returns_err() {
        let dir = lbc_common::test_utils::temp_dir();
        let inputs = lbc_common::test_utils::temp_file(SAMPLE_INPUTS);
        // The output's directory doesn't exist, so the output can't be created.
        let output = dir.path().join("missing").join("witness.wtns");

        let result =
            generate_witness_from_files(&LIB_DIR.join("witness_generator"), inputs.path(), &output);
        assert!(matches!(result, Err(Error::Other(_))), "{result:?}");
    }
}
