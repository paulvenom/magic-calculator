#![allow(unused)]

use std::io;
use std::io::{Write}; 

fn main() {
    print!("Input a number for the magic calculator: ");
    io::stdout().flush().unwrap();
    
    let mut input1: String = String::new();
    io::stdin().read_line(&mut input1);
    let num1 = input1.trim().parse::<f64>().expect("Entry must be a number! ");
    let num1u = input1.trim().parse::<u32>().unwrap();


    print!("Input another number for the magic calculator: ");
    io::stdout().flush().unwrap();
   
    let mut input2= String::new();
    io::stdin().read_line(&mut input2);
    let num2 = input2.trim().parse::<f64>().expect("Entry must be a number! ");
    let num2u = input2.trim().parse::<u32>().unwrap();

    println!("\nAddition: {} + {} = {}", num1, num2, num1 + num2);
    println!("Subtraction: {} - {} = {}", num1, num2, num1 - num2);
    println!("Multiplication: {} * {} = {}", num1, num2, num1 * num2);
    println!("Division: {} / {} = {}", num1, num2, num1 / num2);
    println!("Remainder: {} % {} = {}", num1, num2, num1 % num2);
    println!("Exponent: {}^{} = {}", num1, num2, u32::pow(num1u,num2u));

}
