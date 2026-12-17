fn main() {
    let _x = 5; //This is a statement

    /*
        Statements do not return value, so

        let x = (let y = 6); will raise an error
    */

    /*
        Expressions evaluate to a value and returns
    */

    let y = {
        let x = 3;
        x + 1 // no semicolon! otherwise it will be a statement
    };
    // y will evaluate to 4.

    println!("The value of y is: {y}");

    let z = five();
    println!("The value of z is: {z}");
}

/*
    We must declare the functions return type via (->). In Rust, the return value 
    of the function is synonymous with the value of the final expression in the 
    block of the body of the function. You can return early using 'return' keyword 
    and specifying a value, but most functions return the last expression implicitly.
*/
fn five() -> i32 {
    5
}