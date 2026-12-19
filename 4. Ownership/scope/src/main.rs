fn main() {
    /*
        Rust has a String type and it is allocated on the heap and
        as such is able to store an amount of text unknown to us
        at compile time.

    */

    let _s = String::from("hello"); //allocates memory in the heap for "hello"

    /*
        The way Rust deals with memory allocation is that memory is returned automatically once
        the variable that owns it goes out of scope. e.g. s will be freed once it is out of
        main() scope. That is, Rust calls the drop function once the variable is out of scope!

    */

    // let's look at another version
    let _s1 = String::from("hello");
    let _s2 = _s1;

    /*
        A string is made up of three parts. A pointer to memory that holds the contents of the string, a length, and a capacity.
        This group of data is stored in the stack. On the otherhand, the contents of the string are stored in the heap.

        When we assign s1 to s2, the String type is copied, meaning we copy the pointer, length, and capacity that are on the stack.
        If Rust, instead, copied the heap data it will be very expensive in terms of runtime performance

        Well what happens when we reach out of the scope? s1 and s2 will both try to free the same memory. This is known as a double
        free error and is a memory safety bug. Freeing memory twice can lead to memory corruption, which can potentially lead to
        security vulnerabilities.

        To ensure memory safety, after the line 'let s2 = s1'. Rust considers s1 as no longer valid. Therefore, Rust doesn't need to
        free anything when s1 goes out of scope.

        If we do

        println!({s1}, world!);


        This will raise an error because s1 is an invalid reference! The concept of copying the pointer, length, and capacity without
        copy the data probably sounds like making a shallow copy. However, since Rust also invalidates the first variable, instead of
        being called a shallow copy, it's known as a move. In this example, we say s1 was moved into s2.

    */

    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");

    /*
        The inverse of this is true for the relationship between scoping, ownership, and memory being freed
        via the 'drop' function as well. When you assign a completely new value to an existing variable, Rust
        will call 'drop' and free the original value's memory immediately. In this example, the "hello" variable
        goes out of scope and it dropped.
    */

    /*
        Rust will NEVER automatically create "deep" copies of your data. If we do want to deeply copy the heap data of the String,
        and not just the stack data, we can use a common method called 'clone'.
    */

    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");

    // Consider this

    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");

    /*
        This code is valid! Why? The reason is that types such as integers have a known size at compile time and
        stored entirely on the stack, so copies of the actual values are quick to make. That means there's no reason
        we would prevent x from being valid after we create the variable y.

        Rust has a special annotation called the Copy trait that we can place on types that are stored on the stack,
        as integers are. If a type implements the Copy trait, variables that use it do not move, but rather are
        trivially copied, making them still valid after assignment to another variable.

        Rust won't let us annotate a type with 'Copy' if the type, or any of its part, has implemented the 'Drop' trait.

        Here are some types that implement 'Copy':
            - All the integers, such as u32
            - Boolean
            - All floating-point types
            - char
            - Tuples, if they only contain types that also implement 'Copy'

    */
}
