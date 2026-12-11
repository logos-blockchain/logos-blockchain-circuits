#ifndef FFI_SIGNATURE_HPP
#define FFI_SIGNATURE_HPP

#include "types.hpp"

#ifdef __cplusplus
extern "C" {
#endif

/// Generates a witness by delegating to the circom-generated CLI entry point.
///
/// # Parameters
///
/// - `dat`: Path to the .dat file. Must be extensionless.
/// - `inputs`: Path to the inputs file for the circuit. Must be a JSON file.
/// - `output`: Path to the output file where the witness will be written.
///
/// # Returns
///
/// On success, returns a `Status` with `StatusCode_Ok` and writes the witness to the specified output file.
/// On failure, returns a `Status` with an appropriate error code.
///
/// # Safety
///
/// The circom-generated entry point doesn't validate the files. The behaviour is undefined, typically a crash of the
/// process, if:
///
/// - The .dat file isn't this circuit's own, e.g. if it's empty or truncated.
/// - `output` can't be opened for writing, e.g. if its directory doesn't exist.
Status signature_generate_witness_from_files(const char* dat, const char* inputs, const char* output);

/// Generates a witness from in-memory buffers.
///
/// # Parameters
///
/// - `input`: The `WitnessInput` struct containing the circuit information. `input->dat` must hold this circuit's own
///   .dat file: any other data, e.g. a truncated file, is undefined behaviour.
/// - `output`: Pointer to a `Bytes` struct that will be populated with the generated witness bytes.
///
/// # Returns
///
/// On success, returns a `Status` with `StatusCode_Ok` and populates `output` with the generated witness bytes. The
/// caller is responsible for freeing the resources allocated into `output` by this function using `free_bytes`.
/// On failure, returns a `Status` with an appropriate error code, and `output` will not be modified.
Status signature_generate_witness(const WitnessInput* input, Bytes* output);

#ifdef __cplusplus
}
#endif

#endif
