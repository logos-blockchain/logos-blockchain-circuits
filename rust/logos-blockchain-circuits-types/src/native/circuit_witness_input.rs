use std::{marker::PhantomData, ops::Deref};

use crate::native::{Error, WitnessInput};

/// A circuit whose witness generator data is embedded in its `-sys` crate.
///
/// # Safety
///
/// `DAT` must meet the safety contract of [`CircuitWitnessInput::new`].
pub unsafe trait EmbeddedCircuit<'dat> {
    const DAT: &'dat [u8];
}

pub struct CircuitWitnessInput<'dat, Circuit> {
    inner: WitnessInput<'dat>,
    _phantom: PhantomData<Circuit>,
}

impl<'dat, Circuit> CircuitWitnessInput<'dat, Circuit> {
    /// Creates a witness input from the circuit's witness generator data and
    /// inputs.
    ///
    /// # Arguments
    ///
    /// - `dat`: the witness generator data of this circuit, e.g. the
    ///   `artifacts::CIRCUIT` of its `-sys` crate.
    /// - `inputs_json`: the circuit inputs, as a JSON object.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] if `inputs_json` contains a NUL byte.
    ///
    /// # Safety
    ///
    /// `dat` must be the unmodified `witness_generator.dat` of this circuit,
    /// from the bundle that its `-sys` crate was built with.
    ///
    /// The witness generator doesn't validate it: any other data is undefined
    /// behaviour, typically a crash of the process.
    pub unsafe fn new(dat: &'dat [u8], inputs_json: String) -> Result<Self, Error> {
        let inner = WitnessInput::new(dat, inputs_json)?;
        Ok(Self {
            inner,
            _phantom: PhantomData,
        })
    }
}

impl<'dat, Circuit: EmbeddedCircuit<'dat>> CircuitWitnessInput<'dat, Circuit> {
    /// Creates a witness input with the circuit's embedded witness generator
    /// data.
    ///
    /// Requires the `embedded` feature of the circuit's `-sys` crate, on by
    /// default.
    ///
    /// # Arguments
    ///
    /// - `inputs_json`: the circuit inputs, as a JSON object.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] if `inputs_json` contains a NUL byte.
    pub fn embedded(inputs_json: String) -> Result<Self, Error> {
        // SAFETY: `EmbeddedCircuit` guarantees that `DAT` is this circuit's data.
        unsafe { Self::new(Circuit::DAT, inputs_json) }
    }
}

impl<'dat, Circuit> Deref for CircuitWitnessInput<'dat, Circuit> {
    type Target = WitnessInput<'dat>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

#[cfg(test)]
mod tests {
    use super::{CircuitWitnessInput, EmbeddedCircuit};
    use crate::native::Error;

    struct TestCircuit;
    // SAFETY: the tests don't pass the data to a witness generator.
    unsafe impl EmbeddedCircuit<'static> for TestCircuit {
        const DAT: &'static [u8] = b"embedded";
    }

    fn dat(input: &CircuitWitnessInput<TestCircuit>) -> Vec<u8> {
        let guard = input.as_ffi();
        let dat = &guard.as_ref().dat;
        // SAFETY: `dat` points to `dat.size` bytes that outlive `input`.
        unsafe { std::slice::from_raw_parts(dat.data, dat.size) }.to_vec()
    }

    #[test]
    fn test_new_uses_the_given_dat() {
        // SAFETY: the data isn't passed to a witness generator.
        let input = unsafe { CircuitWitnessInput::new(b"given", "{}".to_owned()) }.unwrap();
        assert_eq!(dat(&input), b"given");
    }

    #[test]
    fn test_new_nul_byte_returns_err() {
        // SAFETY: the data isn't passed to a witness generator.
        let result =
            unsafe { CircuitWitnessInput::<TestCircuit>::new(b"given", "{\0}".to_owned()) };
        assert!(matches!(result, Err(Error::InvalidInput(_))));
    }

    #[test]
    fn test_embedded_uses_the_embedded_dat() {
        let input = CircuitWitnessInput::embedded("{}".to_owned()).unwrap();
        assert_eq!(dat(&input), b"embedded");
    }
}
