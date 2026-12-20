//! Opt-in wall-clock spans and asynchronous world-pass GPU timestamps.
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, SyncSender},
        OnceLock,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
struct Profiler {
    start: Instant,
    tx: SyncSender<Record>,
}
struct Record {
    us: u128,
    thread: String,
    name: &'static str,
    duration_us: u128,
    detail: String,
    flush_ack: Option<mpsc::Sender<()>>,
}
static DROPPED: AtomicU64 = AtomicU64::new(0);
static PROFILER: OnceLock<Option<Profiler>> = OnceLock::new();
fn profiler() -> Option<&'static Profiler> {
    PROFILER.get_or_init(|| {
        let path = std::env::var_os("NFS_MW_PROFILE_DIR")?;
        fs::create_dir_all(&path).ok()?;
        let file = File::create(std::path::Path::new(&path).join(format!("runtime-{}.csv", std::process::id()))).ok()?;
        let (tx, rx) = mpsc::sync_channel::<Record>(65536);
        let epoch = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_micros();
        std::thread::Builder::new().name("profile-writer".into()).spawn(move || {
            let mut out = BufWriter::with_capacity(256*1024,file);
            let mut last_flush=Instant::now();
            let _ = writeln!(out,"# unix_epoch_us={epoch}; wall clock spans; GPU timings require hardware timestamps");
            let _ = writeln!(out,"timestamp_us,thread,name,duration_us,detail");
            loop {
                match rx.recv_timeout(std::time::Duration::from_millis(250)) {
                    Ok(r) => { if let Some(ack)=r.flush_ack { let _=out.flush(); let _=ack.send(()); continue; } let _=writeln!(out,"{},\"{}\",{}, {},\"{}\"",r.us,r.thread.replace('"',"\"\""),r.name,r.duration_us,r.detail.replace('"',"\"\"")); }
                    Err(mpsc::RecvTimeoutError::Timeout) => { let _=out.flush(); }
                    Err(_) => break,
                }
                if last_flush.elapsed().as_millis()>=250 { let _=out.flush(); last_flush=Instant::now(); }
            }
            let _=out.flush();
        }).ok()?;
        Some(Profiler {start:Instant::now(),tx})
    }).as_ref()
}
pub fn enabled() -> bool {
    profiler().is_some()
}
fn record(name: &'static str, at: Instant, duration_us: u128, detail: String) {
    if let Some(p) = profiler() {
        if p.tx
            .try_send(Record {
                us: at.saturating_duration_since(p.start).as_micros(),
                thread: std::thread::current().name().unwrap_or("unnamed").into(),
                name,
                duration_us,
                detail,
                flush_ack: None,
            })
            .is_err()
        {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}
pub struct Span {
    name: &'static str,
    start: Option<Instant>,
}
pub fn span(name: &'static str) -> Span {
    Span {
        name,
        start: enabled().then(Instant::now),
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        if let Some(start) = self.start {
            record(self.name, start, start.elapsed().as_micros(), String::new());
        }
    }
}
pub fn event(name: &'static str, detail: impl Into<String>) {
    if enabled() {
        record(name, Instant::now(), 0, detail.into());
    }
}
pub fn value(name: &'static str, value: f64) {
    if enabled() {
        record(name, Instant::now(), 0, value.to_string());
    }
}
pub fn frame(cpu_ms: f64, gap_ms: f64, steps: usize, dropped_ms: f64) {
    if enabled() {
        event(
            "frame",
            format!(
                "cpu_ms={cpu_ms:.6};gap_ms={gap_ms:.6};steps={steps};dropped_ms={dropped_ms:.6}"
            ),
        );
        if cpu_ms > 50.0 || gap_ms > 100.0 {
            event(
                "stall",
                format!("cpu_ms={cpu_ms:.6};gap_ms={gap_ms:.6};steps={steps}"),
            );
        }
    }
}

/// Flush at shutdown only; never place this blocking barrier in a measured frame.
pub fn flush() {
    if let Some(p) = profiler() {
        event(
            "profile.dropped_records",
            DROPPED.load(Ordering::Relaxed).to_string(),
        );
        let (tx, rx) = mpsc::channel();
        let r = Record {
            us: 0,
            thread: String::new(),
            name: "profile.flush",
            duration_us: 0,
            detail: String::new(),
            flush_ack: Some(tx),
        };
        if p.tx.send(r).is_ok() {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(5));
        }
    }
}

// Read one batch from the preceding submissions without waiting on the GPU.
// Only the two interactive hosts call render_target once per submission.
pub(crate) struct GpuTimer {
    query: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    read: std::sync::Arc<wgpu::Buffer>,
    frames: u32,
    mapping: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl GpuTimer {
    const BATCH: u32 = 32;
    const SIZE: u64 = Self::BATCH as u64 * 16;

    pub fn new(device: &wgpu::Device) -> Option<Self> {
        if !enabled() || !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("world GPU timing"),
            size: Self::SIZE, usage, mapped_at_creation: false,
        });
        Some(Self {
            query: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("world GPU timing"),
                ty: wgpu::QueryType::Timestamp,
                count: Self::BATCH * 2,
            }),
            resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: std::sync::Arc::new(buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ)),
            frames: 0, mapping: Default::default(),
        })
    }

    pub fn begin(&mut self, encoder: &mut wgpu::CommandEncoder, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.frames == Self::BATCH {
            let read = self.read.clone();
            let busy = self.mapping.clone();
            let scale = queue.get_timestamp_period() as f64 / 1e6;
            busy.store(true, Ordering::Release);
            self.read.slice(..).map_async(wgpu::MapMode::Read, move |status| {
                if status.is_ok() {
                    let data = read.slice(..).get_mapped_range();
                    for pair in bytemuck::cast_slice::<u8, u64>(&data).chunks_exact(2) {
                        value("render.gpu_ms", pair[1].saturating_sub(pair[0]) as f64 * scale);
                    }
                    drop(data);
                    read.unmap();
                }
                busy.store(false, Ordering::Release);
            });
            device.poll(wgpu::Maintain::Poll);
            self.frames = 0;
        }
        encoder.write_timestamp(&self.query, 2 * self.frames);
    }

    pub fn end(&mut self, encoder: &mut wgpu::CommandEncoder) {
        encoder.write_timestamp(&self.query, 2 * self.frames + 1);
        self.frames += 1;
        if self.frames == Self::BATCH {
            if self.mapping.load(Ordering::Acquire) {
                self.frames = 0;
                return;
            }
            encoder.resolve_query_set(&self.query, 0..Self::BATCH * 2, &self.resolved, 0);
            encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, Self::SIZE);
        }
    }
}
