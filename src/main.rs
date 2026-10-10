use rand::prelude::*;

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];


struct Reading {
    day: String,
    high: i32,
}

struct Summary {
    average: f64,
    hottest_day: String,
    days_above: usize,
}


fn main() {
    let mut highs: Vec<i32> = vec![72, 68, 75, 81, 79];
    let mut rng = rand::rng();

    highs.push(rng.random_range(60..=100));
    highs.push(rng.random_range(60..=100));

    println!("");
    for i in 0..highs.len() {
        println!("{}: {}", DAYS[i], highs[i]);

        }

    println!("Average temp: {:.2}", average_temp(&highs));

    let hottest = hottest_day(&highs);
    println!("Hottest day: {} ({})", DAYS[hottest], highs[hottest]);

    println!("Days above 75: {}", count_above(&highs, 75));


    let summary = summarize(&log, 75);
    println!("Average temp: {:.2}", summary.average);
    println!("Hottest day: {}", summary.hottest_day);
    println!("Days above 75: {}", summary.days_above);
}



fn average_temp(log: &Vec<i32>) -> f64 {
    if log.is_empty() {
        return 0.0;
    }

    let sum: i32 = log.iter().sum();
    sum as f64 / log.len() as f64
}

fn hottest_day(log: &Vec<i32>) -> usize {
    let mut index = 0;

    for i in 0..log.len() {
        if log[i] > log[index] {
            index = i;
        }
    }


 index

}

fn count_above(log: &Vec<i32>, threshold: i32) -> usize {
    let mut count = 0;

    for temp in log {
        if *temp > threshold {
            count += 1;
        }
    }
    count
}






