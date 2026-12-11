use std::io::Read;

const RESUSE_BUFFER: bool = false;

fn main() {
    /*
    unsafe {
        // try setting this to disable huge pages which makes the number of page faults more
        // like expected
        libc::prctl(libc::PR_SET_THP_DISABLE, 1, 0, 0, 0);
    }
    */

    let test_path = std::env::args().nth(1).expect("test file not provided");

    let file_len = std::fs::metadata(&test_path).unwrap().len();
    let pages = (file_len + 4096 - 1) / 4096;
    let huge_pages = (file_len + (2 << 20) - 1) / (2 << 20);
    println!(
        "testing with file length {file_len} which would be {pages} 4 KiB pages or {huge_pages} 2 MiB pages"
    );
    let mut input_buffer = vec![0; file_len.try_into().unwrap()];

    if RESUSE_BUFFER {
        let mut file = std::fs::File::open(&test_path).unwrap();

        assert!(file.read(&mut input_buffer).unwrap() == usize::try_from(file_len).unwrap());

        // file closes here
    } else {
        let mut file = std::fs::File::open(&test_path).unwrap();
        let mut input_buffer = vec![0; file_len.try_into().unwrap()];

        assert!(file.read(&mut input_buffer).unwrap() == usize::try_from(file_len).unwrap());

        // file closes here
    }

    let page_faults = perf_tools::get_page_faults();
    println!("got total page faults in program {page_faults}");
}
