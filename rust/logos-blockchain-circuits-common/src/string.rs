use std::path::{Path, PathBuf};

use lbc_types::native::Error;

pub fn as_null_terminated_string(string: &str) -> Result<std::ffi::CString, Error> {
    std::ffi::CString::new(string).map_err(|error| {
        Error::InvalidInput(Some(format!(
            "Could not convert string to CString: {error}"
        )))
    })
}

pub fn path_as_null_terminated_string(path: &Path) -> Result<std::ffi::CString, Error> {
    let path = path.to_str().ok_or_else(|| {
        Error::InvalidInput(Some(format!(
            "Could not convert the path to a string: {}",
            path.display()
        )))
    })?;
    as_null_terminated_string(path)
}

/// Removes the `.dat` extension of `path`, if it has one.
#[must_use]
pub fn strip_dat_extension(path: &Path) -> PathBuf {
    if path.extension() == Some("dat".as_ref()) {
        path.with_extension("")
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::strip_dat_extension;

    #[test]
    fn test_strip_dat_extension_removes_dat() {
        assert_eq!(strip_dat_extension(Path::new("x/a.dat")), Path::new("x/a"));
    }

    #[test]
    fn test_strip_dat_extension_removes_only_the_last_dat() {
        assert_eq!(
            strip_dat_extension(Path::new("x/a.dat.dat")),
            Path::new("x/a.dat")
        );
    }

    #[test]
    fn test_strip_dat_extension_keeps_path_without_extension() {
        assert_eq!(strip_dat_extension(Path::new("x/a")), Path::new("x/a"));
    }

    #[test]
    fn test_strip_dat_extension_keeps_other_extension() {
        assert_eq!(
            strip_dat_extension(Path::new("x/a.json")),
            Path::new("x/a.json")
        );
    }
}
