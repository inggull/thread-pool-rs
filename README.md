# thread-pool-rs

간단한 러스트 스레드 풀입니다.

## Dependencies

* `time`: <https://github.com/inggull/time-rs>
* `log`: <https://github.com/inggull/log-rs>

## Example

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    println!("total count: {}", total_count);
    Ok(())
}
```
