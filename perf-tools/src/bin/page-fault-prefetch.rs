fn main() {
    unsafe {
        // disable huge pages
        libc::prctl(libc::PR_SET_THP_DISABLE, 1, 0, 0, 0);
    }

    const PAGES: usize = 4096;
    const PAGE_SIZE: usize = 4096;
    const ALLOCATION_SIZE: usize = PAGES * PAGE_SIZE;

    println!("Pages touched,Page faults");
    for pages_to_touch in 0..256 {
        // mmap PAGES * PAGE_SIZE memory
        let pointer = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                ALLOCATION_SIZE,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };

        {
            let memory = unsafe { &mut *(pointer as *mut [u8; ALLOCATION_SIZE]) };

            let start_page_faults = perf_tools::get_page_faults();
            let bytes_to_touch = pages_to_touch * PAGE_SIZE;
            for i in 0..bytes_to_touch {
                memory[i] = i as u8;
            }
            let end_page_faults = perf_tools::get_page_faults();
            assert!(end_page_faults >= start_page_faults);
            let page_faults = end_page_faults - start_page_faults;
            println!("{pages_to_touch},{page_faults}");
        }

        unsafe {
            libc::munmap(pointer, ALLOCATION_SIZE);
        }
    }
}
