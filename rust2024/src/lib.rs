//! Edition-specific executable labs are in examples/.

//! Borrowing rules reject overlapping exclusive borrows.
//! ```compile_fail
//! let mut x = 1;
//! let a = &mut x;
//! let b = &mut x;
//! *a += *b;
//! ```
//! A borrowed reference cannot outlive its owner.
//! ```compile_fail
//! let r;
//! { let s = String::from("temporary"); r = &s; }
//! println!("{r}");
//! ```
//! A moved string cannot be used again.
//! ```compile_fail
//! let a = String::from("owned");
//! let b = a;
//! println!("{a} {b}");
//! ```
