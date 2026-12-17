fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    /*
        It's good to note that the condition MUST be bool. For example

        if number {
            println!("condition was true");
        }  else {
            println!("condition was false");
        }

        would throw an error. Unlike other languages, Rust will not automatically try to convert non-Boolean types to Boolean.
    */

    let condition = true;
    let number = if condition { 5 } else { 6 }; // Since if statements are expression
    // let number = if condition { 5 } else { "hi" } does not work. Compiler needs to know data type of number

    println!("The value of number is: {number}");

    /*
        One way you may use a loop is to pass the result of that operation
        out of the loop to the rest of the code. To do this, you can add
        the value you want to returned after the 'break' expression.
        For example
    */

    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The value of result is: {result}");

    //You can also return from inside a loop. While break only exits the current loop, return always exits the current function

    /*
        If you have multiple loops, break and continue apply to the innermost loop at that point.
        You can optionally specify a loop label on a loop that you can use break and continue with.
    */

    let mut count = 0;
    'count_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'count_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // Rust also has while loops!

    let mut number = 3;

    while number != 0 {
        println!("{number}!");
        number -= 1;
    }
    println!("LIFTOFF!!!");

    //We may also use while loops to loop through collections

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);
        index += 1;
    }

    // a faster way is using a for each loop

    for element in a {
        println!("the value is: {element}");
    }

    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}
