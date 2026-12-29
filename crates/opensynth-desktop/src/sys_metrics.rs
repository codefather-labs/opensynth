//! Zero-dependency real-time process CPU % and RAM (MB) telemetry for the OpenSynth UI.
//! Sampled lazily on the UI thread (~2 Hz) — never called from the real-time audio thread.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct ResourceSnapshot {
    pub cpu_percent: f32,
    pub ram_mb: f32,
}

pub struct ResourceMonitor {
    last_sample: Instant,
    last_proc_ns: u64,
    cpu_cores: f32,
    pub current: ResourceSnapshot,
}

impl Default for ResourceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceMonitor {
    pub fn new() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get() as f32)
            .unwrap_or(4.0)
            .max(1.0);
        let proc_ns = query_process_cpu_ns();
        let ram_mb = query_process_ram_mb();
        Self {
            last_sample: Instant::now(),
            last_proc_ns: proc_ns,
            cpu_cores: cores,
            current: ResourceSnapshot {
                cpu_percent: 0.0,
                ram_mb,
            },
        }
    }

    /// Refresh CPU % and RAM MB at most once every 450 ms.
    pub fn poll(&mut self) -> ResourceSnapshot {
        let now = Instant::now();
        let dt = now.duration_since(self.last_sample);
        if dt < Duration::from_millis(450) {
            return self.current;
        }
        let proc_ns = query_process_cpu_ns();
        let d_proc = proc_ns.saturating_sub(self.last_proc_ns) as f64;
        let d_wall = dt.as_nanos().max(1) as f64;
        // Total CPU % normalized across logical cores (0..100%)
        let raw_pct = ((d_proc / d_wall) * 100.0 / (self.cpu_cores as f64)) as f32;
        self.current.cpu_percent = (self.current.cpu_percent * 0.35 + raw_pct * 0.65).clamp(0.0, 100.0);
        self.current.ram_mb = query_process_ram_mb();
        self.last_sample = now;
        self.last_proc_ns = proc_ns;
        self.current
    }
}

#[cfg(target_os = "windows")]
fn query_process_cpu_ns() -> u64 {
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    impl FileTime {
        fn to_ns(self) -> u64 {
            let ticks = ((self.high as u64) << 32) | (self.low as u64);
            ticks.saturating_mul(100) // FILETIME is in 100-ns intervals
        }
    }
    extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessTimes(
            h_process: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    unsafe {
        let mut c = FileTime::default();
        let mut e = FileTime::default();
        let mut k = FileTime::default();
        let mut u = FileTime::default();
        if GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) != 0 {
            k.to_ns().saturating_add(u.to_ns())
        } else {
            0
        }
    }
}

#[cfg(target_os = "windows")]
fn query_process_ram_mb() -> f32 {
    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn K32GetProcessMemoryInfo(
            h_process: *mut core::ffi::c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }
    unsafe {
        let mut pmc = ProcessMemoryCounters {
            cb: core::mem::size_of::<ProcessMemoryCounters>() as u32,
            ..Default::default()
        };
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            pmc.working_set_size as f32 / (1024.0 * 1024.0)
        } else {
            0.0
        }
    }
}

#[cfg(target_os = "linux")]
fn query_process_cpu_ns() -> u64 {
    0
}

#[cfg(target_os = "linux")]
fn query_process_ram_mb() -> f32 {
    if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
        if let Some(pages) = s.split_whitespace().nth(1).and_then(|v| v.parse::<u64>().ok()) {
            return (pages * 4096) as f32 / (1024.0 * 1024.0);
        }
    }
    0.0
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn query_process_cpu_ns() -> u64 {
    0
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn query_process_ram_mb() -> f32 {
    0.0
}
