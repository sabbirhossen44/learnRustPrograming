// lesson 5 - match
pub fn lesson5() {
  let status = "pending";

  match status {
    "pending" => println!("The status is pending"),
    "completed" => println!("The status is completed"),
    "rejected" => println!("The status is rejected"),
    _ => println!("The status is unknown"),
  };
}

