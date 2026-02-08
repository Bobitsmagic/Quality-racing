use std::time::{Duration, Instant};

pub struct FrameTimer {
    start_time: Instant,
    it_counter: u64,
    time_per_frame: f64,
}

impl FrameTimer {
    pub fn new(hz: f64) -> Self {
        FrameTimer {
            start_time: Instant::now(),
            it_counter: 0,
            time_per_frame: hz.recip(),
        }
    }

    pub fn restart(&mut self) {
        self.start_time = Instant::now();
        self.it_counter = 0;
    }

    pub fn wait(&mut self) {
        self.it_counter += 1;
        let lag = self.lag_behind();

        if lag < 0.0 {
            // thread::sleep(Duration::from_secs_f64(-lag));
            spin_sleep::sleep(Duration::from_secs_f64(-lag));
        }
    }

    pub fn lag_behind(&self) -> f64 {
        let target_time = self.time_per_frame * self.it_counter as f64;
        let elapsed_time = self.start_time.elapsed().as_secs_f64();

        return elapsed_time - target_time;
    }
}
