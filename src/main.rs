fn main() {
    let name = "life";
    let val  = 42;
    let arr = [1, 2, 3, 4, 5];

    println!("Hello, {}! The answer is {}.", name, val);
    println!("{0} likes {1}, and {1} likes {0}", "Ferris", "Rust");
    eprint!("Error: Something went wrong!\n");
    println!("Array contents: {:?}", arr);
    println!("Array contents: {:#?}", arr);

}
