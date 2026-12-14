mod lesson2;
mod lesson3;
mod lesson4;
mod lesson5;

// learn rust programming 
fn main() {
    let name = "Sabbir Hossen";
    let age = 25;
    let mut balance = 1000.00;

    println!("name: {}", name);
    println!("age: {}", age);
    println!("balance: {} taka", balance);

    balance = balance + 500.00;
    println!("Top-up er por balance: {} taka", balance);

    balance = balance - 200.00; 
    println!("Diposit er por balance: {} taka", balance);

    println!("lesson2 item print");
    lesson2::main();

    println!("lesson3 item print");
    lesson3::lesson3();

    println!("lesson4 item print");
    lesson4::lesson4();

    println!("lesson5 item print");
    lesson5::lesson5();
}
