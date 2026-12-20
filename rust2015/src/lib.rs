//! Borrow checker negative examples.
//! ```compile_fail,E0382
//! let a = String::from("data");
//! let b = a;
//! println!("{}", a);
//! ```
//! ```compile_fail,E0499
//! let mut n = 0;
//! let a = &mut n;
//! let b = &mut n;
//! *a += *b;
//! ```
