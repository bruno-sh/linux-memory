use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::path::{Path, PathBuf};

use crate::LibraryError;

pub struct Memory {
    path: PathBuf,
    file: File,
}

impl Memory {
    pub fn with_id(id: u32) -> Result<Self, LibraryError> {
        let memory_path = format!("/proc/{}/mem", id);
        let memory_path = Path::new(&memory_path);

        if !memory_path.exists() {
            return Err(LibraryError::InvalidProcess(
                "could not find memory file, process might not exist".to_string(),
            ));
        }

        let mut options = OpenOptions::new();
        options.read(true);
        options.write(true);

        let file = options.open(&memory_path)?;

        let mut memory_path = memory_path.to_path_buf();
        memory_path.pop();

        let memory = Memory {
            path: memory_path,
            file: file,
        };

        return Ok(memory);
    }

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
                let memory_path = entry.path().join("mem");
                let memory_path = Path::new(&memory_path);

                let mut options = OpenOptions::new();
                options.read(true);
                options.write(true);

                let file = options.open(&memory_path)?;

                let mut memory_path = memory_path.to_path_buf();
                memory_path.pop();

                let memory = Memory {
                    path: memory_path,
                    file: file,
                };

                return Ok(memory);
            }
        }

        return Err(LibraryError::InvalidProcess(
            "could not find memory file by name, process might not exist".to_string(),
        ));
    }

    pub fn module(&self, name: &str) -> Result<u64, LibraryError> {
        let maps = self.path.join("maps");
        let maps = File::open(maps)?;

        for line in BufReader::new(maps).lines() {
            let line = line?;
            if line.ends_with(name) {
                let mut parts = line.split('-'); // “We don't break userspace!”
                if let Some(address) = parts.next() {
                    let address: u64 = match u64::from_str_radix(address, 16) {
                        Ok(a) => a,
                        Err(e) => {
                            return Err(LibraryError::UnknownModule(format!(
                                "could not parse maps address to u64 ({})",
                                e.to_string()
                            )));
                        }
                    };

                    return Ok(address);
                }
            }
        }

        return Err(LibraryError::UnknownModule(format!(
            "could not find \"{}\" module address",
            name
        )));
    }

    pub fn write<T: Default + Copy>(&mut self, value: T, address: u64) -> Result<(), LibraryError> {
        let mut value: T = value;
        let slice = unsafe {
            std::slice::from_raw_parts_mut(&mut value as *mut T as *mut u8, size_of::<T>())
        };

        self.file.seek(std::io::SeekFrom::Start(address))?;
        self.file.write_all(slice)?;

        return Ok(());
    }

    pub fn read<T: Default + Copy>(&mut self, address: u64) -> Result<T, LibraryError> {
        let mut buf: T = Default::default();
        let slice = unsafe {
            std::slice::from_raw_parts_mut(&mut buf as *mut T as *mut u8, size_of::<T>())
        };

        self.file.seek(std::io::SeekFrom::Start(address))?;
        self.file.read_exact(slice)?;

        return Ok(buf);
    }
}
