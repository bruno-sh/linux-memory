# linux-memory
A minimalist library focused on memory writing/reading on Linux processes.

> [!IMPORTANT]
> This library is considered complete for me, but it will continue to receive maintenance and new features that I find necessary or at least minimally interesting.

## Features

<details>
<summary> Writing to other processes' memory </summary>

### Example:

```rust
use linux_memory::{Process, LibraryError};

fn main() {
    let mut process = Process::with_name("example.x86_64").unwrap();
    process.write(0x1A, 0xFFFFFF).unwrap();
}
```
</details>

<details>
<summary> Reading other processes' memory </summary>

### Example:

```rust
use linux_memory::{Process, LibraryError};

fn main() {
    let mut process = Process::with_name("example.x86_64").unwrap();
    let value: i32 = process.read(0xFFFFFF).unwrap();
    
    println("The provided value is: {value}");
}
```
</details>

<details>
<summary> Getting other processes' module address </summary>

### Example:

```rust
use linux_memory::Process;

fn main() {
    let example = Process::with_name("example.x86_64").unwrap();
    let address = example.module("module.so").unwrap();
    
    println!("The 'module.so' address is: {address}");
 ```
</details>
<br>

See more about the features at the [documentation](https://docs.rs/linux-memory/latest/linux_memory/).

## Contributing
1. No LLM-generated contributions. (including code, documentation, and text)
2. Pull requests are welcome. For major changes, open an issue first to discuss them.
3. Please make sure to test and update the documentation as appropriate.
