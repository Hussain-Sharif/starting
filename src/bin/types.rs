

 fn test_fun(x:i32,y:i32, readings:&[i32])  {

    println!("test_fun: x = {x}, y = {y}");
 }

 


fn main(){
    println!("u8: {} to {}", u8::MIN,u8::MAX);
    println!("usize: {} to {}", usize::MIN,usize::MAX);
    println!("isize: {} to {}", isize::MIN,isize::MAX);
    println!("i8: {} to {}", i8::MIN,i8::MAX);

    let population = 8_100_000_000_i64;
    let small = 7u8;
    let mask = 0xff;
    let flags = 0b1010_0001;
    let permissions = 0o755;
    let letter = b'R';
    let price = 19.99;
    let ratio: f32 = 0.75;
    let distance = 1.5e3;

    println!("{population} {small} {mask} {flags} {permissions} {letter}");

    println!("{} {} {}  total= {}", ratio as f64, price as f32, distance as f64, ratio as f64 * price / distance as f64);

    println!("{}", -2.7_f64 as u32);
    println!("{} {} {}", 9/3, 9.0/3.0, 9.0_f32 / 3.0_f32);
    print!("Now Learn Array, Tuple, and Unit Type");
    // ----------------------------------------------
    println!("-----------------------------------------");

    let mut players = ("Ferris", 42, true, 0.000);
    players.0 = " the crab";
    players.3 += 42.0;
    println!("{players:?}");

    let (name,_,_,_) = players;
    println!("name = {name}");

    let mut a0=0;
    let mut a1=1;
    let (a1,a0) = (a0,a1);
    println!("a0 = {a0}, a1 = {a1}");

    // Arrays
    let readings = [10, 20, 30, 40, 50];
    let z = [0u8;5];
    
    println!("readings = {:?}", readings);
    println!("z = {:?}", z);
    
    let result = test_fun(a0,a1,&readings); // returns unit type
    
    let result1 = {
        let l = 10;
        let b = 10;
        l*b
    };

    println!("result = {:?}", result);
    println!("result1 = {:?}", result1);

    




}