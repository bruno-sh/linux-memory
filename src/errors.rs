#[derive(Debug)]
pub enum LibraryError {
    InvalidProcess(String),
    UnknownModule(String),
    IOError(String),
}

impl From<std::io::Error> for LibraryError {
    fn from(value: std::io::Error) -> Self {
        Self::IOError(value.to_string())
    }
}
