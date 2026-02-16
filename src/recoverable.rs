
use std::fs::File;
use std::io::{self, Read};
use std::result::Result;

//propagation of a custom error
pub fn div(a: u64, b: u64) -> Result<i64, String> {
    if b == 0 {
        Err("division par zero interdite".to_string())
    } else {
        Ok((a / b) as i64)
    }
}

//propagation of the error object
fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}
