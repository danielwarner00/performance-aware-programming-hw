// experiment to show the performance effect of huge pages
// to run provide a large input file, for example cargo run --release --bin huge-pages -- ../haversine/pairs.json

use perf_tools::RepetitionTester;
use std::io::Read;

fn main() {
    let test_path = std::env::args().nth(1).expect("test file not provided");
    let timeout_seconds = 5f64;

    let file_len = std::fs::metadata(&test_path).unwrap().len();
    let pages = (file_len + 4096 - 1) / 4096;
    let huge_pages = (file_len + (2 << 20) - 1) / (2 << 20);
    println!(
        "testing with file length {file_len} which would be {pages} 4 KiB pages and {huge_pages} 2 MiB pages"
    );

    let run_test = |message| {
        let mut tester = RepetitionTester::new(timeout_seconds);

        while tester.continue_test() {
            let mut file = std::fs::File::open(&test_path).unwrap();

            // required by std::slice::from_raw_parts_mut
            assert!(file_len < isize::MAX as u64);

            // for example, with a 1075491709 byte file this allocates 512 2 MiB pages and 428 4
            // KiB pages for the rest of the data that doesn't fill a full 2 MiB page
            let pointer = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    file_len as usize,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                    -1,
                    0,
                )
            };

            // TODO be rigorous about overflow

            let input_buffer =
                unsafe { std::slice::from_raw_parts_mut(pointer as *mut u8, file_len as usize) };

            tester.start();

            assert!(file.read(input_buffer).unwrap() == usize::try_from(file_len).unwrap());

            tester.end();

            unsafe {
                libc::munmap(pointer, file_len as usize);
            }

            // file closes here
        }

        tester.print_stats(message, file_len);
    };

    run_test("file read with huge pages enabled");

    perf_tools::disable_huge_pages();
    run_test("file read with huge pages disabled");
}
