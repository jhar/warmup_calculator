use std::env;

fn round_down_to_nearest(x: f64, min_plate_size: f64) -> f64 {
    (x / min_plate_size).floor() * min_plate_size
}

/* struct Set {
    comment: String,
    exercise: String,
    reps: u8,
    unit: String,
    video_url: String,
    weight: u8,
}*/

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <number>", args[0]);
        return;
    }


    let training_max: f64 = match args[1].parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number", args[1]);
            return;
        }
    };

    let min_plate_size: f64 = match args[2].parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number", args[2]);
            return;
        }
    };

    let calc = |percent: f64| -> f64 {
        round_down_to_nearest(training_max * percent, min_plate_size)
    };

    let warmup = format!(r#"{}x5, {}x4, {}x3, {}x2, {}x1"#, calc(0.5), calc(0.6), calc(0.7), calc(0.8), calc(0.9));

    println!("{}", warmup);
}
