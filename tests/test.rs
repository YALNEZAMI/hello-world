fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Cannot divide by zero");
    }
    a / b
}
fn add(a: i32, b: i32) -> i32 {
    a + b
}
#[test]
#[should_panic]
fn test_divide_by_zero() {
    divide(10, 0);
}
#[test]
fn test_add_result() -> Result<(), String> {
    if add(2, 2) == 4 {
        Ok(())
    } else {
        Err("Wrong result".to_string())
    }
}
