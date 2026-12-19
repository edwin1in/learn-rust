fn main() {
    /*
        Unlike a pointer, a reference is guaranteed to point to a valid value of a particular type
        for the life of that reference. We can define a function such that it takes a reference to an
        object instead of taking ownership of the value.
    */
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of {s1} is {len}.");

    /*
        Just as variables are immutable, so are references. We're not allowed to modify something 
        we have reference to. Instead, we may use a mutable reference. 
    */

    let mut s = String::from("hello"); //change s to be mut

    change(&mut s); //we create a mutable reference &mut s

    /*
        If you have a mutable reference to a value, you can have no other references to that value.
        This code that attempts to create two mutable references to s will fail.

        let mut s = String::from("hello");

        let r1 = &mut s;
        let r2 = &mut s;

        println!("{r1}, {r2}");

        will raise an error. The benefit of having this restriction is that Rust
        can prevent data races at compile time. A data race is similar to a race condition
        and happens when these three behaviors occur
            - Two or more pointers access the same data at the same time
            - At least one of the pointers is being used to write to the data
            - There's no mechanism being used to synchronize access to the data
    */


    //As always, we can use curly brackets to create a new scope, allowing for multiple mutable references, just not simultaneous ones

    {
        let r1 = &mut s;
    }

    let r2 = &mut s;


    /*
        Rust enforces a similar rule for combining mutable and immutable references.
        The code results in an error

        let mut s = String::from("hello");

        let r1 = &s //no problem
        let r2 = &s //no problem
        let r3 &mut s; //BIG PROBLEM

        println!({r1}, {r2}, {r3});

        Users of an immutable reference don’t expect the value to suddenly change out from under them! 
        However, multiple immutable references are allowed because no one who is just reading the data 
        has the ability to affect anyone else’s reading of the data.

        Reference's scope starts from where it is introduced and continues through the last time
        that reference is used


        let mut s = String::from("hello");

        let r1 = &s; //no problem
        let r2 = &s; //no problem
        println!({r1} and {r2});

        //Variables r1 and r2 will not be used after this point.

        let r3 = &mut s; // no problem
        println!("{r3}")

        The scopes of the immutable references r1 and r2 end after the println! where they are last used,
        which is before the mutable reference r3 is created.
    
    */
}

fn calculate_length(s: &String) -> usize {
    s.len();
} //Here, s goes out of scope. But becuase s does not have ownership of what
  //it refers to, the String is not dropped

fn change(some_str: &mut String) {
    some_str.push_str(", world");
}