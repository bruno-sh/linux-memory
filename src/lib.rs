#![cfg(target_os = "linux")]
#![deny(unsafe_code)]

/*!
# linux-memory
A minimalist and simple library focused on memory management for Linux processes.

## Installation

> [!IMPORTANT]
> This library is considered complete for me, but it will continue to receive maintenance and new features that I find necessary or at least minimally interesting.

You can use the package manager [Cargo](https://doc.rust-lang.org/cargo/) to install [linux-memory](https://github.com/bruno-sh/linux-memory).
You can also copy the newest version number from [crates.io](https://crates.io/crates/linux-memory) and paste into your Cargo.toml file.

## Getting Started
The best way to start is to follow this step-by-step example.
The demo example I'm going to use here is a program that gets a process handler with the process name and gets a specified module address and then prints that module address.

> [!WARNING]
> It is not recommended to use unwrap in your actual code, you may need/want to deal with errors with [LibraryError](https://docs.rs/linux-memory/latest/linux_memory/enum.LibraryError.html).

```rust
use linux_memory::Process; // imports the process struct

fn main() {
    let example = Process::with_name("example.x86_64").unwrap(); // gets the process hander
    let address = example.module("module.so").unwrap(); // gets the module's address

    println!("The 'module.so' address is: {address}"); // prints the module address
}
```

That's not all, you should continue, making your prototypes yourself by reading the [documentation](https://docs.rs/linux-memory/latest/linux_memory/).

## Contributing
1. No LLM-generated contributions. (including code, documentation, and text)
2. Pull requests are welcome. For major changes, open an issue first to discuss them.
3. Please make sure to test and update the documentation as appropriate.
!*/

mod errors;
mod process;

pub use errors::LibraryError;
pub use process::Process;
