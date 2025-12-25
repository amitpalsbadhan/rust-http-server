use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

// using a type alias for the closure makes the signature cleaner
type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    // spinning up the pool with a set size
    // panics if size is zero, keep it simple
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();
        
        // wrapping the receiver in arc/mutex so multiple workers 
        // can safely share it and lock when pulling a job
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    // sending the closure down the pipe
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        // if this fails, the receiver is likely dropped
        if let Some(sender) = &self.sender {
            sender.send(job).unwrap();
        }
    }
}

// implementing drop to clean up threads gracefully
impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            println!("shutting down worker {}", worker.id);
            
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            // acquiring the lock to get the job
            // using .lock().unwrap() is fine here because if it's poisoned
            // we have bigger problems
            let message = receiver.lock().unwrap().recv();

            match message {
                Ok(job) => {
                    // println!("worker {} got a job; executing.", id);
                    job();
                }
                Err(_) => {
                    // channel disconnected, time to bail
                    // println!("worker {} disconnected; shutting down.", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}
