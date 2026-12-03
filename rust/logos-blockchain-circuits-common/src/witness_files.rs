use std::path::{Path, PathBuf};

use lbc_types::{
    CircuitDat, CircuitWitnessInput,
    native::{Error, Witness},
};

/// Generates a witness from files with `generate_witness`, the in-memory
/// witness generator of the circuit whose data is `Dat::DAT`.
///
/// `dat` is the path of the `.dat` file without its extension. The file must
/// hold `Dat::DAT`: the witness generator trusts every offset in it, so any
/// other data, e.g. an empty or truncated file, is rejected.
///
/// `output` is written only if the witness is generated.
///
/// # Errors
///
/// - [`Error::InvalidInput`] if the `.dat` file doesn't hold `Dat::DAT`, or the
///   inputs file isn't valid UTF-8 or holds a NUL byte.
/// - [`Error::Other`] if a file can't be read or `output` can't be written.
/// - Any error of `generate_witness`.
pub fn generate_witness_from_files<Dat>(
    dat: &Path,
    inputs: &Path,
    output: &Path,
    generate_witness: impl FnOnce(&CircuitWitnessInput<'static, Dat>) -> Result<Witness, Error>,
) -> Result<(), Error>
where
    Dat: CircuitDat<'static>,
{
    let dat = with_dat_extension(dat);
    if read(&dat, "dat")? != Dat::DAT {
        return Err(Error::InvalidInput(Some(format!(
            "The dat file {} does not hold the data that the witness generator was built with",
            dat.display()
        ))));
    }

    let inputs_json = String::from_utf8(read(inputs, "inputs")?).map_err(|error| {
        Error::InvalidInput(Some(format!(
            "The inputs file {} is not valid UTF-8: {error}",
            inputs.display()
        )))
    })?;
    let witness = generate_witness(&CircuitWitnessInput::new(inputs_json)?)?;

    std::fs::write(output, witness.as_ref()).map_err(|error| {
        Error::Other(Some(format!(
            "Could not write the witness to {}: {error}",
            output.display()
        )))
    })
}

/// Appends `.dat` to `dat`, as circom's witness generator does.
fn with_dat_extension(dat: &Path) -> PathBuf {
    let mut path = dat.as_os_str().to_owned();
    path.push(".dat");
    PathBuf::from(path)
}

fn read(path: &Path, kind: &str) -> Result<Vec<u8>, Error> {
    std::fs::read(path).map_err(|error| {
        Error::Other(Some(format!(
            "Could not read the {kind} file {}: {error}",
            path.display()
        )))
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use lbc_types::{
        CircuitDat, CircuitWitnessInput,
        native::{Error, Witness},
    };

    use super::generate_witness_from_files;

    const WITNESS: &[u8] = b"witness";

    struct TestDat;
    impl CircuitDat<'static> for TestDat {
        const DAT: &'static [u8] = b"circuit data";
    }

    /// A stand-in for a circuit's in-memory witness generator. It returns
    /// `WITNESS`.
    fn generate_witness()
    -> impl FnOnce(&CircuitWitnessInput<'static, TestDat>) -> Result<Witness, Error> {
        |_| Ok(Witness::from(bytes::Bytes::from_static(WITNESS)))
    }

    /// Writes `dat` to `<dir>/circuit.dat` and `inputs` to `<dir>/inputs.json`,
    /// and returns the `.dat` path without its extension.
    fn write_files(dir: &Path, dat: &[u8], inputs: &[u8]) -> PathBuf {
        std::fs::write(dir.join("circuit.dat"), dat).unwrap();
        std::fs::write(dir.join("inputs.json"), inputs).unwrap();
        dir.join("circuit")
    }

    #[test]
    fn test_writes_the_witness() {
        let dir = tempfile::tempdir().unwrap();
        let dat = write_files(dir.path(), TestDat::DAT, b"{}");
        let output = dir.path().join("witness.wtns");

        generate_witness_from_files(
            &dat,
            &dir.path().join("inputs.json"),
            &output,
            generate_witness(),
        )
        .unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), WITNESS);
    }

    #[test]
    fn test_other_dat_returns_err() {
        let mut corrupted = TestDat::DAT.to_vec();
        corrupted[0] ^= 1;
        let truncated = &TestDat::DAT[..TestDat::DAT.len() - 1];
        let longer = [TestDat::DAT, b"\0"].concat();

        for other_dat in [&[][..], truncated, &corrupted, &longer] {
            let dir = tempfile::tempdir().unwrap();
            let dat = write_files(dir.path(), other_dat, b"{}");
            let output = dir.path().join("witness.wtns");

            let result = generate_witness_from_files::<TestDat>(
                &dat,
                &dir.path().join("inputs.json"),
                &output,
                |_| panic!("The witness generator ran with the wrong dat."),
            );
            assert!(matches!(result, Err(Error::InvalidInput(_))), "{result:?}");
            assert!(!output.exists());
        }
    }

    #[test]
    fn test_unreadable_files_return_err() {
        let dir = tempfile::tempdir().unwrap();
        let dat = write_files(dir.path(), TestDat::DAT, b"{}");
        let inputs = dir.path().join("inputs.json");
        let output = dir.path().join("witness.wtns");
        let missing = dir.path().join("missing");

        let result = generate_witness_from_files(&missing, &inputs, &output, generate_witness());
        assert!(matches!(result, Err(Error::Other(_))), "{result:?}");
        let result = generate_witness_from_files(&dat, &missing, &output, generate_witness());
        assert!(matches!(result, Err(Error::Other(_))), "{result:?}");
        assert!(!output.exists());

        std::fs::write(&inputs, b"\xff").unwrap();
        let result = generate_witness_from_files(&dat, &inputs, &output, generate_witness());
        assert!(matches!(result, Err(Error::InvalidInput(_))), "{result:?}");
        assert!(!output.exists());
    }

    #[test]
    fn test_unwritable_output_returns_err() {
        let dir = tempfile::tempdir().unwrap();
        let dat = write_files(dir.path(), TestDat::DAT, b"{}");
        // The output's directory doesn't exist, so the output can't be created.
        let output = dir.path().join("missing").join("witness.wtns");

        let result = generate_witness_from_files(
            &dat,
            &dir.path().join("inputs.json"),
            &output,
            generate_witness(),
        );
        assert!(matches!(result, Err(Error::Other(_))), "{result:?}");
    }

    #[test]
    fn test_failed_generation_does_not_write_output() {
        let dir = tempfile::tempdir().unwrap();
        let dat = write_files(dir.path(), TestDat::DAT, b"{}");
        let output = dir.path().join("witness.wtns");

        let result = generate_witness_from_files::<TestDat>(
            &dat,
            &dir.path().join("inputs.json"),
            &output,
            |_| Err(Error::Other(None)),
        );
        assert!(matches!(result, Err(Error::Other(None))), "{result:?}");
        assert!(!output.exists());
    }
}
