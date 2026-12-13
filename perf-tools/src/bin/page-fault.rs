use perf_tools::RepetitionTester;
use std::io::Read;

const RESUSE_BUFFER: bool = false;

fn main() {
    // try setting this to disable huge pages which makes the number of page faults more
    // like expected
    unsafe {
        libc::prctl(libc::PR_SET_THP_DISABLE, 1, 0, 0, 0);
    }

    let test_path = std::env::args().nth(1).expect("test file not provided");
    let timeout_seconds = 5f64;

    let file_len = std::fs::metadata(&test_path).unwrap().len();
    let pages = (file_len + 4096 - 1) / 4096;
    println!("testing with file length {file_len} which would be {pages} 4 KiB pages");
    let mut input_buffer = vec![0; file_len.try_into().unwrap()];

    if RESUSE_BUFFER {
        let mut tester = RepetitionTester::new(timeout_seconds);

        while tester.continue_test() {
            let mut file = std::fs::File::open(&test_path).unwrap();

            tester.start();

            assert!(file.read(&mut input_buffer).unwrap() == usize::try_from(file_len).unwrap());

            tester.end();

            // file closes here
        }

        tester.print_stats("file read with reusing buffer", file_len);
    } else {
        let mut tester = RepetitionTester::new(timeout_seconds);

        while tester.continue_test() {
            let mut file = std::fs::File::open(&test_path).unwrap();
            let mut input_buffer = vec![0; file_len.try_into().unwrap()];

            tester.start();

            assert!(file.read(&mut input_buffer).unwrap() == usize::try_from(file_len).unwrap());

            tester.end();

            // file closes here
        }

        tester.print_stats("file read with recreating buffer", file_len);
    }

    let page_faults = perf_tools::get_page_faults();
    println!("got total page faults in program {page_faults}");
}
