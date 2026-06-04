fn main() {
    // TODO: Destructure the `cat` tuple in one statement so that the println works.
    // let /* your pattern here */ = cat;
    let (name, age): (&str, u8) = ("Lenovo laptop", 1);

    println!("{name} is {age} years old");
}
