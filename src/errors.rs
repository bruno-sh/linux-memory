/// Contains all library errors
#[derive(Debug)]
pub enum LibraryError {
    /// Process was not found in the virtual filesystem
    ProcessNotFound,
    /// Module was not found in the maps of the process
    ModuleNotFound,
    /// Generic I/O errors, mainly memory/write
    IOError(String),
}

impl From<std::io::Error> for LibraryError {
    fn from(value: std::io::Error) -> Self {
        Self::IOError(value.to_string())
    }
}
