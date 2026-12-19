fn main() {
    let reference = no_dangle();
}

fn dangle() -> &String { // dangle returns a reference to a String
    let s = String::from("hello"); // s is a new string

    &s // we return a reference to the String, s
} // Here, s goes out of scope and is dropped, so its memory goes away.
  // Danger!

fn no_dangle() -> String {
    let s = String::from("hello");

    s //This works because ownership is moved
} 