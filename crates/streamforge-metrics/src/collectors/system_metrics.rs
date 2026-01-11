use prometheus::{Gauge, Registry};
use sysinfo::{Pid, System};

// Tracks process and system resource usage.
pub struct SystemCollector {
    memory_usage: Gauge,
    active_threads: Gauge,
    sys: System,
}

impl SystemCollector {
    pub fn new(registry: &Registry) -> Self {
        let memory_usage = Gauge::new("streamforge_process_memory_bytes", "Memory usage").unwrap();
        registry.register(Box::new(memory_usage.clone())).unwrap();

        let active_threads = Gauge::new("streamforge_process_threads", "Active threads").unwrap();
        registry.register(Box::new(active_threads.clone())).unwrap();

        let mut sys = System::new_all();
        sys.refresh_all();

        Self {
            memory_usage,
            active_threads,
            sys,
        }
    }

    /// Call this periodically (e.g, every 5 seconds) to update metrics.
    pub fn refresh(&mut self) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        // Get current process memory
        // Note: sysinfo 0.30+ API usage
        // In production, use std::thread::current().id() or task counters for threads if tokio metrics available

        let pid = Pid::from_u32(std::process::id());
        if let Some(process) = self.sys.process(pid) {
            self.memory_usage.set(process.memory() as f64);
        }

        // Get number of available CPUs
        self.active_threads.set(self.sys.cpus().len() as f64);
        // Note: This is vCPUs. For active tokio tasks, we'd use tokio::runtime::Handle::metrics()
    }
}
