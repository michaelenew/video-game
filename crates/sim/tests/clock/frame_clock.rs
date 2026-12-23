//! The frame clock: the calling thread's CPU time where the OS has one, the
//! wall clock where it has not (decision 0004, docs/world/decisions).
//!
//! Another process or thread taking the core for a slice is the machine, not
//! the code, and it showed in the wall number: the same chase measured 201 k
//! ns idle and up to 405 k ns with the cores oversubscribed, but 192 k ns
//! either way on thread CPU time. The budget number is unchanged; only what is
//! counted against it is. A uniformly slow core is not removed by this.
//!
//! One file for every budget test that times a thread's work: `sim`'s and
//! `net`'s include it by path.

pub use imp::now;

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    target_pointer_width = "64"
))]
mod imp {
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock_id: i32, tp: *mut Timespec) -> i32;
    }
    /// `CLOCK_THREAD_CPUTIME_ID`: 3 in Linux's `<linux/time.h>`, 16 in macOS's `<time.h>`.
    #[cfg(target_os = "linux")]
    const CLOCK_THREAD_CPUTIME_ID: i32 = 3;
    #[cfg(target_os = "macos")]
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;

    pub struct Stamp(u128);
    pub fn now() -> Stamp {
        let mut t = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `t` is a valid, writable timespec for the call's duration.
        let r = unsafe { clock_gettime(CLOCK_THREAD_CPUTIME_ID, &mut t) };
        assert_eq!(r, 0, "clock_gettime(CLOCK_THREAD_CPUTIME_ID) failed");
        Stamp(t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128)
    }
    impl Stamp {
        pub fn elapsed_ns(&self) -> u128 {
            now().0 - self.0
        }
    }
}

#[cfg(not(all(
    any(target_os = "linux", target_os = "macos"),
    target_pointer_width = "64"
)))]
mod imp {
    pub struct Stamp(std::time::Instant);
    pub fn now() -> Stamp {
        Stamp(std::time::Instant::now())
    }
    impl Stamp {
        pub fn elapsed_ns(&self) -> u128 {
            self.0.elapsed().as_nanos()
        }
    }
}
