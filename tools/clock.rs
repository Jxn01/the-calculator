//! For tests that limit how long something takes, included by path: time on the processor, as other programs may be running.

use std::time::Duration;

unsafe extern "C" {
    fn clock_gettime(clock: i32, time: *mut [i64; 2]) -> i32;
}

/// CLOCK_THREAD_CPUTIME_ID of Linux.
const THIS_THREAD: i32 = 3;

/// How long this thread has worked so far. Waiting for other programs does not count.
pub fn worked() -> Duration {
    let mut time = [0; 2];
    // SAFETY: the clock writes seconds and nanoseconds, both 64 bits wide here, into the place it is given.
    assert_eq!(unsafe { clock_gettime(THIS_THREAD, &mut time) }, 0);
    Duration::new(time[0] as u64, time[1] as u32)
}
