use perf_tools::RepetitionTester;
use std::os::fd::AsRawFd;

fn main() {
    let test_path = std::env::args().nth(1).expect("test file not provided");
    let file_len: usize = std::fs::metadata(&test_path)
        .unwrap()
        .len()
        .try_into()
        .unwrap();
    let timeout_seconds = 5f64;
    let file = std::fs::File::open(test_path).unwrap();

    {
        let mut tester = RepetitionTester::new(timeout_seconds);

        while tester.continue_test() {
            let pointer = unsafe {
                let p = libc::mmap(
                    std::ptr::null_mut(),
                    file_len,
                    libc::PROT_READ,
                    libc::MAP_SHARED,
                    file.as_raw_fd(),
                    0,
                );
                assert!(p != libc::MAP_FAILED);
                p as *mut u8
            };

            {
                let mapped_file = unsafe { std::slice::from_raw_parts(pointer, file_len) };
                let mut sum = 0u64;

                tester.start();

                for &byte in mapped_file {
                    sum = sum.wrapping_add(byte.into());
                }

                tester.end();

                print!("{}", sum); // to prevent getting the loop optimized out
            }

            unsafe {
                assert!(libc::munmap(pointer as *mut std::ffi::c_void, file_len) == 0);
            }
        }

        println!("");
        tester.print_stats("std::fs::read", file_len as u64);
    }
}
