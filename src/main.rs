const LIFE_NUM: i32 = 42;

/*
A const can't be built from a let variable, 
because the variable's value only exists once the program runs:
        const MAX_PLAYERS: u32 = players * 2;
  |                              ^^^^^^^ non-constant value
    Here players is variable created using let, so it can't be used to create a const.
*/


fn main() {
    let _unused = 5;
    let name = "life";
    let val  = 42;
    let arr = [1, 2, 3, 4, 5];

    println!("Hello, {}! The answer is {}.", name, val);
    println!("{0} likes {1}, and {1} likes {0}", "Ferris", "Rust");
    eprint!("Error: Something went wrong!\n");
    println!("Array contents: {:?}", arr);
    println!("Array contents: {:#?}", arr);

}
