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
    let initial_highs: Vec<i32> = vec![72, 68, 75, 81, 79];
    let mut rng = rand::rng();

    let mut log: Vec<Reading> = Vec::new();
    for i in 0..DAYS.len() {
	let temp = if i < initial_highs.len() { 
	    initial_highs[i]
	} else {
	    rng.random_range(60..=100)
	};

	log.push(Reading {
	    day: DAYS[i].to_string(),
	    high: temp,
	});
    }

    println!("Temperature Log:");
    for entry in &log {
	println!("{}: {}", entry.day, entry.high);
    }

    let summary = summarize(&log, 75);
    println!("Average temp: {:.2}", summary.average);
    println!("Hottest day: {}", summary.hottest_day);
    println!("Days above 75: {}", summary.days_above);
}



fn average_temp(log: &Vec<Reading>) -> f64 {
    if log.is_empty() {
        return 0.0;
    }

    let sum: i32 = log.iter().map(|r| r.high).sum();
    sum as f64 / log.len() as f64
}

fn hottest_day(log: &Vec<Reading>) -> usize {
    let mut index = 0;

    for i in 0..log.len() {
        if log[i].high > log[index].high {
            index = i;
        }
    }


 index

}

fn count_above(log: &Vec<Reading>, threshold: i32) -> usize {
    let mut count = 0;

    for entry in log {
        if entry.high > threshold {
            count += 1;
        }
    }
    count
}

fn summarize(log: &Vec<Reading>, threshold: i32) -> Summary {
    Summary {
        average: average_temp(log),
        hottest_day: if log.is_empty() {
            String::new()
        } else {
            log[hottest_day(log)].day.clone()
        },
        days_above: count_above(log, threshold),
    }
}




