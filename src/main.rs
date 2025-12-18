use std::io;

fn main() {
    println!("=== Converting Temperatures ===");

    println!("Choose your conversion: \n(1) Fahrenheit to Celsius \n(2) Celsius to Fahrenheit");

    let mut chosen = String::new();

    io::stdin()
        .read_line(&mut chosen)
        .expect("Failed to read line");

    let chosen: u8 = match chosen.trim().parse() {
        Ok(num) => num,
        Err(_) => 1,
    };

    if chosen == 1 {
        fahrenheit_to_celsius();
    } else {
        celsius_to_fahrenheit();
    }
}


fn fahrenheit_to_celsius() {
    println!("Input temperature in Fahrenheit: ");

    let mut temperature = String::new();

    io::stdin()
        .read_line(&mut temperature)
        .expect("Failed to read line");

    let temperature: f32 = match temperature.trim().parse() {
        Ok(num) => num,
        Err(_) => return,
    };

    let celsius = (temperature - 32.0) * 5.0/9.0;

    println!("{:.0}°C", celsius);
}


fn celsius_to_fahrenheit() {
    println!("Input temperature in Celsius: ");

    let mut temperature = String::new();

    io::stdin()
        .read_line(&mut temperature)
        .expect("Failed to read line");

    let temperature: f32 = match temperature.trim().parse() {
        Ok(num) => num,
        Err(_) => return,
    };

    let fahrenheit = (temperature * 9.0/5.0) + 32.0;

    println!("{:.1}°C", fahrenheit);
}

