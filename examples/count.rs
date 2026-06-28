fn main() -> Result<(), Box<dyn std::error::Error>> {
    // With Thread Pool
    let mut start = std::time::Instant::now();
    // create thread pool with optimal available worker threads
    let mut thread_pool = thread_pool::ThreadPool::new(std::thread::available_parallelism()?.get());

    let mut job_handlers = Vec::new();
    for _ in 0..10000 {
        // enqueue job and store handler
        let job_handler = thread_pool.enqueue_job(move || {
            let mut count = 0;
            for _ in 0..10000 {
                count += 1;
            }
            count
        })?;
        job_handlers.push(job_handler);
    }

    let mut total_count = 0;
    for job_handler in job_handlers {
        // get result from handler
        total_count += job_handler.get();
    }
    let mut end = start.elapsed().as_millis();
    println!("\x1b[93mWith Thread Pool\x1b[0m\ntotal count: {}, duration: {}ms", total_count, end);

    // Without Thread Pool
    start = std::time::Instant::now();
    total_count = 0;
    for _ in 0..10000 {
        for _ in 0..10000 {
            total_count += 1;
        }
    }
    end = start.elapsed().as_millis();
    println!("\x1b[93mWithout Thread Pool\x1b[0m\ntotal count: {}, duration: {}ms", total_count, end);
    Ok(())
}