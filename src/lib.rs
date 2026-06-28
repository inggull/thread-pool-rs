// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub struct JobHandler<T> {
    receiver: std::sync::mpsc::Receiver<T>,
}

impl<T> JobHandler<T> {
    pub fn get(&self) -> T {
        self.receiver.recv().unwrap()
    }
}

pub struct ThreadPool {
    worker_threads: Vec<std::thread::JoinHandle<()>>,
    sender: Option<std::sync::mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>>, // 선입 선출 구조
}

// 생성 시에 개수가 정해진 정적 스레드 풀을 구현한다
impl ThreadPool {
    pub fn new(num_threads: usize) -> ThreadPool {
        let mut worker_threads = Vec::with_capacity(num_threads);
        let (sender, receiver) = std::sync::mpsc::channel();
        let receiver = std::sync::Arc::new(std::sync::Mutex::new(receiver));
        for _ in 0..num_threads {
            let receiver_clone = receiver.clone();
            worker_threads.push(std::thread::spawn(move || worker_thread(receiver_clone)));
        }
        ThreadPool { worker_threads, sender: Some(sender) }
    }

    pub fn enqueue_job<F, T>(&mut self, job: F) -> Result<JobHandler<F::Output>, std::sync::mpsc::SendError<Box<dyn FnOnce() + Send + 'static>>>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.sender.as_ref().unwrap().send(Box::new(move || {
            if let Err(e) = sender.send(job()) {
                log::error!("{}", e);
            }
        }))?;
        Ok(JobHandler { receiver })
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // `Sender`를 인위적으로 버리지 않으면 풀의 스레드에서 recv 대기 상태로 정지하기 때문에 메인 스레드는 첫 번째 join 함수를 호출한 후에 영원히 정지하게 된다
        std::mem::drop(self.sender.take()); // `drop` 함수는 구조체의 소유권을 필요로 하기에 소유권이 변경되지 않게 `take` 함수를 사용한다
        while let Some(worker_thread) = self.worker_threads.pop() {
            if let Err(e) = worker_thread.join() {
                log::error!("{:?}", e);
            }
        }
    }
}

fn worker_thread(receiver: std::sync::Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Box<dyn FnOnce() + Send + 'static>>>>) {
    loop {
        // `recv` 함수가 반환되는 순간 뮤텍스가 `unlock` 된다
        let job = receiver.lock().unwrap().recv();
        if let Ok(job) = job {
            job();
        } else {
            break;
        }
    }
}