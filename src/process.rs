use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::path::{Path, PathBuf};

use crate::{LibraryError, Primitive};

/// Contains process path and the memory file descriptor
pub struct Process {
    path: PathBuf,
    /// Memory file descriptor
    file: File,
}

impl Process {
    /// Returns the desired process with the provided id.
    ///
    /// ```rust
    /// use linux_memory::{Process, LibraryError};
    /// let process: Result<Process, LibraryError> = Process::with_id(1234);
    /// ```
    pub fn with_id(id: u32) -> Result<Self, LibraryError> {
        let process_path = format!("/proc/{}/mem", id);
        let process_path = Path::new(&process_path);

        if !process_path.exists() {
            return Err(LibraryError::ProcessNotFound);
        }

        let mut options = OpenOptions::new();
        options.read(true);
        options.write(true);

        let file = options.open(&process_path)?;

        let mut process_path = process_path.to_path_buf();
        process_path.pop();

        let process = Process {
            path: process_path,
            file: file,
        };

        Ok(process)
    }

    /// Returns the first process with the provided name.
    ///
    /// ```rust
    /// use linux_memory::{Process, LibraryError};
    /// let process: Result<Process, LibraryError> = Process::with_name("example.x86_64");
    /// ```
    pub fn with_name(name: &str) -> Result<Self, LibraryError> {
        let processes = format!("/proc/");
        let processes = Path::new(&processes);

        for entry in processes.read_dir()? {
            let entry = entry?;

            let file_name = entry.file_name();
            let Some(entry_name) = file_name.to_str() else {
                continue;
            };

            if entry_name.chars().all(|c| !c.is_numeric()) {
                continue;
            }

            let comm = entry.path().join("comm");
            let mut comm = File::open(&comm)?;

            let mut process_name = String::new();
            comm.read_to_string(&mut process_name)?;

            // comm is truncated to 15 bytes + null character byte + new line
            if name.starts_with(&process_name.trim()) {
                let process_path = entry.path().join("mem");
                let process_path = Path::new(&process_path);

                let mut options = OpenOptions::new();
                options.read(true);
                options.write(true);

                let file = options.open(&process_path)?;

                let mut process_path = process_path.to_path_buf();
                process_path.pop();

                let process = Process {
                    path: process_path,
                    file: file,
                };

                return Ok(process);
            }
        }

        Err(LibraryError::ProcessNotFound)
    }

    /// Returns the module address with the provided name.
    ///
    /// ```rust
    /// use linux_memory::{Process, LibraryError};
    /// let process = Process::with_name("example.x86_64")?;
    /// let address = process.module("module.so")?;
    /// ```
    pub fn module(&self, name: &str) -> Result<u64, LibraryError> {
        let maps = self.path.join("maps");
        let maps = File::open(maps)?;

        for line in BufReader::new(maps).lines() {
            let line = line?;
            if line.ends_with(name) {
                let mut parts = line.split('-');
                if let Some(address) = parts.next() {
                    let address: u64 = match u64::from_str_radix(address, 16) {
                        Ok(a) => a,
                        Err(_) => {
                            continue;
                        }
                    };

                    return Ok(address);
                }
            }
        }

        Err(LibraryError::ModuleNotFound)
    }

    /// Writes the provided value to the memory address
    ///
    /// ```rust
    /// use linux_memory::{Process, LibraryError};
    /// let mut process = Process::with_name("example.x86_64")?;
    /// process.write(0x1A, 0xFFFFFF)?;
    /// ```
    pub fn write<T: Primitive>(&mut self, value: T, address: u64) -> Result<(), LibraryError> {
        let mut value: T = value;
        let slice = unsafe {
            std::slice::from_raw_parts_mut(&mut value as *mut T as *mut u8, size_of::<T>())
        };

        self.file.seek(std::io::SeekFrom::Start(address))?;
        self.file.write_all(slice)?;

        Ok(())
    }

    /// Reads the provided type of the memory address
    ///
    /// ```rust
    /// use linux_memory::{Process, LibraryError};
    /// let mut process = Process::with_name("example.x86_64")?;
    /// let value: i32 = process.read(0xFFFFFF)?;
    /// ```
    pub fn read<T: Default + Primitive>(&mut self, address: u64) -> Result<T, LibraryError> {
        let mut buf: T = Default::default();
        let slice = unsafe {
            std::slice::from_raw_parts_mut(&mut buf as *mut T as *mut u8, size_of::<T>())
        };

        self.file.seek(std::io::SeekFrom::Start(address))?;
        self.file.read_exact(slice)?;

        Ok(buf)
    }
}
