use std::io;
use std::fs::File;
use std::io::prelude::*;

fn con_pow(x: u64) -> [u64; 10] {
    let mut empty_array: [u64; 10]= [0; 10];
    empty_array[0] = x;
    for i in 1..10 {
        empty_array[i] = empty_array[i-1] * x;
    }

    empty_array
}

fn collatz(x: u64) -> u64 {
    if x.is_multiple_of(2) {
        x / 2
    } else {
        3*x + 1
    }
}

fn whole_collatz(number: u64) -> [u64; 10] {
    let mut arr = con_pow(number);
    let mut after_arr = [0; 10];

    for j in 0..arr.len() {
            for _i in 1..100 {
                arr[j] = collatz(arr[j]);
                if arr[j] == 1 {
                    after_arr[j] = arr[j];
                    break
                }
            }
            after_arr[j] = arr[j];
        }

    after_arr
}

fn get_coords(x: u64, y: u64) -> (String, u64) {
    (x.to_string(), y)
}

fn main() -> std::io::Result<()> {

    let mut buffer = String::new();
    let stdin = io::stdin(); // We get `Stdin` here.

    let res = loop {
        buffer.clear();
        println!("Enter a number");  
        let result = stdin.read_line(&mut buffer);
        
        match result {
            Ok(_length) => {println!("ok")},
            Err(_) => {
                break false;
            }
        }

        let mut number: u64 = match buffer.trim().parse() {
            Ok(value) => value,
            Err(_) => {
                println!("!!! not a number!!!");
                break true;
            }
        };

        if number == 0 {
            break false;
        }

        number += rand::random_range(0..5);
        println!("New value of x: {}", number);

        let after_arr: [u64; 10] = whole_collatz(number);        

        let mut file = File::create("xyz.txt").expect("!!!create file failed!!!");
        let mut answer: String = String::new();

        for e in after_arr {
            answer.push_str(&e.to_string());
            answer.push(' ');
        }

        file.write_all(answer.as_bytes()).expect("!!!write to file failed!!!");
    };

    if res {
        println!("There was an error");
    } else {
        println!("User chose to stop the program by typing 0");
    }

    // 12
    let mut a = 0;
    let mut b = 0;
    let guess = rand::random_range(1..100);
    'outer: for i in 1..10 {
        for j in 1..10 {
            a = i;
            b = j;
            if guess == 10 * i + j {
                break 'outer
            }
        }
    }

    let (u, v) = get_coords(a, b);
    println!("The random coords are: {u}{v}");
    

    Ok(())
}
