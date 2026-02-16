mod unrecoverable; 
mod recoverable;

use recoverable::div; // importe la fonction
use unrecoverable::divPanic;
use std::fs::File;
use std::io::ErrorKind;


fn main() {
/**
        UNRECOVERABLE PART
*/
// println!("{}",divPanic(3,0));




/**
        RECOVERABLE PART

*/
println!("");
let quotien= match div(1,0){
    Ok(res)=> res,
    Err(error)=> -1,
};
println!("{}",quotien);

// let greeting_file_result = File::open("hello.txt");

//     let _greeting_file = match greeting_file_result {
//         Ok(file) => file,
//         Err(error) => panic!("Problem opening the file: {error:?}"),

//         // Err(error) => match error.kind() {
//         //     ErrorKind::NotFound => match File::create("unkown.txt") {
//         //         Ok(fc) => fc,
//         //         Err(e) => panic!("Problem creating the file: {e:?}"),
//         //     },
//         //     _ => {
//         //         panic!("Problem opening the file: {error:?}");
//         //     }
//         // },
//     };






}