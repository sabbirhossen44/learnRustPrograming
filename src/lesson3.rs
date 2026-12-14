// lesson 3 - Function

pub fn lesson3() {
  let balance = add_balance(10.00, 20.00);
  println!("Add balance ar por: {} taka", balance);

  let after_withdraw = remove_balance(balance, 5.00);
  println!("After withdraw: {} taka", after_withdraw);
  
}

fn add_balance(balance: f64, amount: f64) -> f64 {
  balance + amount
}

fn remove_balance(balance: f64, amount: f64) -> f64 {
  let new_balance: f64 = balance - amount;
  new_balance
}
