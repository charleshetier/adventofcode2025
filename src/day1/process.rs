use std::fs;
use std::io::BufReader;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::File::open("./src/day1/day1.txt")?;
    let reader = BufReader::new(file);

    let (count, zero_clicks) = super::decoder::resolve_password(reader)?;

    println!("Password step1 = {}", count );
    println!("Password step 2= {}", count + zero_clicks);
    Ok(())
}