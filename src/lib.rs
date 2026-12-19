#![cfg(target_os = "linux")]
#![doc = include_str!("../README.md")]

mod errors;
mod process;
mod private {
    pub trait Sealed {}
}

macro_rules! implement_primitive {
    ($($t:ty),*) => {
        $(  impl private::Sealed for $t {} impl Primitive for $t {} )*
    };
}

pub use errors::LibraryError;
pub use process::Process;

pub trait Primitive: private::Sealed {}

implement_primitive!(f32, f64);
implement_primitive!(i8, i16, i32, i64, i128);
implement_primitive!(u8, u16, u32, u64, u128);
implement_primitive!(isize, usize);
