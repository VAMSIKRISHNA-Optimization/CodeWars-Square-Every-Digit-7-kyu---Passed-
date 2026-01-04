fn square_digits(num: u64) -> u64 
{
    let number_string = num.to_string();
   
    let digits: Vec<u64> = number_string
                          .chars()
                          .map(|c| c.to_digit(10).expect("Invalid digit") as u64)
                          .map(|v| v*v)
                          .collect();
    
    let string_squares: String = digits
                                .iter()
                                .map(|v| v.to_string())
                                .collect();
                                
    let final_number: u64 = string_squares.parse().expect("Too large for u64");
    final_number
    
}

fn main ()
{
    println!("{:?}", square_digits(9119));
}
