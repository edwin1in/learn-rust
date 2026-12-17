fn main() {
    let mut x = 5;
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");

    /*
        By default variables in Rust are immutable.

        fn main(){
            let x = 5;
            println!("The value of x is {x}");
            x = 6;
            println!("The value of x is {x}");
        }

        This would raise a compilation error. The Rust compiler guarantees that when you state that
        a value won't change, it really won't change, so you don't have to keep track of it yourself.
        Your code is thus easier to reason through.

        But mutability can be useful, and so adding "mut" in front of the variable name makes it mutable.
    */

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    /*
        "const" variables are ALWAYS immutable. Consts can be declared in any scope, including global scope.
    */

    let y = 5;

    let y = y + 1; // This y variable "shadows" the first y variable, which means the compiler will see this.

    /*
        Shadowing is different from making a variable mutable via 'mut' keyword. We'll get a compile-time error if we
        accidentally try to reassign to this variable without using the 'let' keyword.

        The other difference between 'mut' and shadowing is that because we are effectively creating a new
        variable when we use the 'let' keyword again, i.e. we can change the type of the value but reuse same name;

    */
    {
        let y = y * 2;
        println!("The value of y  in the inner scope is: {y}");
    }

    println!("The value of y  in the outer scope is: {y}");


    /*  
        Rust also has two primite types floating-point numbers: f32 and f64.
        Default is f64 because on modern CPUs, it's roughly the same speed
        as f32 but is capable of more precision. All floating-point types are signed.
    */

    let x = 2.0; // f64
    let y: f32 = 3.0; // f32


    /*
        Rust also allows tuples. 
    */

    let tup: (i32, f64, u8) = (500, 6.4, 1);

    let (x, y, z) = tup; // we may also match variables like this

    let five_hundred = tup.0; // or access them like this

    // Rust also has arrays

    let a: [i32, 5] = [1,2,3,4,5];

    //or we may initilize it to contain the same elements 

    let a: [3; 5];

}
