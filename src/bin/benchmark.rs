use particles::{worlds::get_spiral, *};
use std::time::Instant;
use std::fs::File;
use std::io::Write;

fn main() {
    let sizes = vec![10, 50, 100, 200, 500];

    let mut file = File::create("v1_benchmark_results.csv").unwrap();
    writeln!(file, "size,avg_time_per_step_ns").unwrap();
    println!("size,avg_time_per_step_ns");

    for size in sizes {
        let mut world = get_spiral(size);
        let mut total_time: u128 = 0;

        for _ in 0..10000 {
            let start = Instant::now();
            step(&mut world);
            let elapsed = start.elapsed();
            total_time += elapsed.as_nanos();
        }

        let avg_time = total_time / 10000;
        writeln!(file, "{},{}", size, avg_time).unwrap();
        println!("{},{}", size, avg_time);
    }
}