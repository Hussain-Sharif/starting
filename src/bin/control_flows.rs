fn ticket_price(age: u32) -> u32 {
    if age < 12 {
        return 8;
    } else if age >= 65 {
        return 10;
    }
    15
}

/*
or we can have alternate way:
fn ticket_price(age: u32) -> u32 {
    if age < 12 {
        8
    } else if age >= 65 {
        10
    } else {
        15
    }
}


both are same => nobody is going to give me error.
*/

fn main(){

    let result1 = {
        let l = 10;
        let b = 10;
        l*b
    };

    /*
    The condition must be a bool. Rust never treats a number, 
    an empty string or anything else as "truthy", 
    so compare explicitly: if count != 0, not if count. 
    You can combine conditions with &&, || and ! from the primitive types bool.
     */

    if result1 > 50{
        println!("result1 is greater than 50");
    }

    println!("{}",if result1 > 50 {"shit >50"} else {"shit <=50"});


    // let stock = 0;
    // let status = if stock > 0 { stock } else { "sold out" };
    // println!("{status}");
    //// The above piece of code will error due to type mismatch, because stock is an integer and "sold out" is a string. Both the branches should have same type.


    /*
    let points = 120;
    let bonus = if points > 100 {
        10
    };
    println!("{bonus}");
     */
// This above  piece of code will error because the else branch is missing. 
// Without else, the if evaluates to () when the condition is false, 
// which doesn't match 10. Add an else branch with a value of the same type.




    /// loops: 



    for age in [7, 40, 70] {
        println!("age {age}: {}", ticket_price(age));
    }

    let mut n=10;
    let mut steps = 0; 

    let total_steps = loop{
        if(n==1){
            break steps;
        }
        n = if n%2==0 {n/2} else {3*n+1};
        steps += 1;
    };
    println!("total_steps = {total_steps}");


    // loop with label
    let grid = [[3, 8, 1], [4, 0, 7], [9, 2, 5]];

    'rows: for row in grid {
        for cell in row {
            if cell == 0 {
                println!("found a zero, skipping to next row");
                continue 'rows;
            }
            println!("cell = {cell}");
        }
    }

    for i in (1..=3).rev() {
        print!("{i}... ");
    }
    println!("go!");
 
    for minute in (0..60).step_by(15) {
        println!("10:{minute:02}");
    }
}