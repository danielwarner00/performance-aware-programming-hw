fn write_loop(buffer: &mut [u8]) {
    for (i, byte) in buffer.iter_mut().enumerate() {
        std::hint::black_box(());
        *byte = i as u8;
    }
}

fn main() {
    const SIZE: usize = 1 << 20;
    let mut tester = perf_tools::RepetitionTester::new(5f64);
    while tester.continue_test() {
        let mut buffer = vec![0u8; SIZE];
        tester.start();
        write_loop(&mut buffer);
        tester.end();
        std::hint::black_box(buffer);
    }
    tester.print_stats("completed test", SIZE as u64);
    let max_bytes_per_clock = SIZE as f64 / tester.get_min_time() as f64;
    println!("maximum bytes per clock: {}", max_bytes_per_clock);
}
