fn main() {
    const PAGES: usize = 512;
    const HUGE_PAGE_SIZE: usize = 2 << 20;
    const ALLOCATION_SIZE: usize = PAGES * HUGE_PAGE_SIZE;

    println!("Pages touched,Page faults");
    for pages_to_touch in 0..256 {
        // mmap PAGES * PAGE_SIZE memory
        let pointer = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                ALLOCATION_SIZE,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };

        {
            let memory = unsafe { &mut *(pointer as *mut [u8; ALLOCATION_SIZE]) };

            let start_page_faults = perf_tools::get_page_faults();
            let bytes_to_touch = pages_to_touch * HUGE_PAGE_SIZE;
            for (i, byte) in memory.iter_mut().enumerate().take(bytes_to_touch) {
                *byte = i as u8;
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
