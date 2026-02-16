// use std::fs::File;
// use std::io::{self, Read};
use std::result::Result;

//propagation of a custom error
pub fn divPanic(a: u64, b: u64) -> u64 {
    if b == 0 {
        panic!("cannot divide by 0 baby !");
    } else {
        return a/b;
    }
}