# linux-memory
A minimalist and simple library focused on memory management for Linux processes.

## Installation

> [!IMPORTANT]
> This library is considered complete for me, but it will continue to receive maintenance and new features that I find necessary or at least minimally interesting.

You can use the package manager [Cargo](https://doc.rust-lang.org/cargo/) to install [linux-memory](https://github.com/bruno-sh/linux-memory).
You can also copy the newest version number from [crates.io](https://crates.io/crates/linux-memory) and paste into your Cargo.toml file.

## Getting Started
The best way to start is to follow this example step by step.
The demo example I will use as an example here is a program that gets a running process and obtains a specified module address.

First, you need to get the process using `Process::with_name`, which will provide the main functions:

> [!WARNING]
> It is not recommended to use unwrap in your actual code, you may need/want to deal with errors with [LibraryError](https://docs.rs/linux-memory/latest/linux-memory/enum.LibraryError.html).

```rust
use linux_memory::Process;

fn main() {
    let example = Process::with_name("example.x86_64").unwrap();
}
```

However, this does absolutely nothing but give you an exit code of 0 or 1.
Once the process is ready, you can use the [module function](https://docs.rs/linux-memory/latest/linux-memory/struct.Process.html#method.module) to get the module's address.

```rust
use linux_memory::Process;

fn main() {
    let example = Process::with_name("example.x86_64").unwrap();
    let address = example.module("module.so").unwrap();

    println!("The 'module.so' address is: {address}");
}
```

That's not all, you should continue, making your prototypes yourself by reading the [documentation](https://docs.rs/linux-memory/latest/linux-memory/).

## Contributing
1. No LLM-generated contributions. (including code, documentation, and text)
2. Pull requests are welcome. For major changes, open an issue first to discuss them.
3. Please make sure to test and update the documentation as appropriate.
