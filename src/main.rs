use std::io;

fn main() {
    println!("Welcome to the Fibonacci number generator!");
    loop {
        println!("Please enter the position of the Fibonacci number you want to generate: ");
        let mut n = String::new();

        io::stdin().read_line(&mut n)
            .expect("Failed to read line");

        let n: u32 = match n.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };
        
        if n == 0 {
            println!("The 0-th Fibonacci number is: 0");
            continue;
        }
                
        let mut prev = 0;
        let mut curr = 1;

        for _ in 2..=n {
                let mut fib = prev + curr;
                prev = curr;
                curr = fib;
        }

        println!("The {}-th Fibonacci number is: {}", n, curr);
    }
}
