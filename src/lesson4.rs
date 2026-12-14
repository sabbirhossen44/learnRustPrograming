// lesson 4 - if / else
pub fn lesson4() {
    let balance: f64 = 25.00;
    let amount: f64 = 20.00;

    if amount <= balance {
        println!("Withdrawal hobe: {} taka", amount);
    } else {
        println!(
            "Balance kom! Balance ase {} taka, haicho {} taka",
            balance, amount
        );
    }

    let age: i32 = 25;
    
    if age > 18 {
        println!("Adult");
    }else {
        println!("Minor")
    }
}
