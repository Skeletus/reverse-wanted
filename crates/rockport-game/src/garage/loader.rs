//! A single, latest-request-wins CPU assembler. GPU uploads stay on the host
//! thread. Holding down a direction cannot create an unbounded work queue.
use super::Preview;
use nfsmw_render::Scene;
use rockport_runtime::garage::Showroom;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
};

type Loaded = (Preview, Result<Scene, String>);
#[derive(Default)]
struct Mailbox {
    pending: Option<Preview>,
    ready: Option<Loaded>,
    stopping: bool,
}

pub struct Loader {
    wanted: Option<Preview>,
    shared: Arc<(Mutex<Mailbox>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Loader {
    pub fn new(root: PathBuf) -> Self {
        let shared = Arc::new((Mutex::new(Mailbox::default()), Condvar::new()));
        let worker = shared.clone();
        let thread = thread::spawn(move || {
            let mut showroom = Showroom::new(root);
            let mut cache = VecDeque::<(Preview, Scene)>::new();
            let (lock, wake) = &*worker;
            loop {
                let key = {
                    let mut mail = wake
                        .wait_while(lock.lock().unwrap(), |m| m.pending.is_none() && !m.stopping)
                        .unwrap();
                    if mail.stopping {
                        break;
                    }
                    mail.pending.take().unwrap()
                };
                // Retain the active scene and two adjacent previews for fast
                // reversals. Mesh copies share immutable texture memory.
                let scene = match cache.iter().position(|(k, _)| k == &key) {
                    Some(index) => Ok(cache.remove(index).unwrap().1),
                    None => showroom.load(&key),
                };
                if let Ok(scene) = &scene {
                    cache.push_front((key.clone(), scene.clone()));
                    cache.truncate(3);
                }
                let mut mail = lock.lock().unwrap();
                if mail.pending.is_none() {
                    mail.ready = Some((key, scene));
                }
            }
        });
        Self {
            wanted: None,
            shared,
            thread: Some(thread),
        }
    }

    pub fn request(&mut self, key: &Preview) {
        if self.wanted.as_ref() == Some(key) {
            return;
        }
        self.wanted = Some(key.clone());
        let (lock, wake) = &*self.shared;
        let mut mail = lock.lock().unwrap();
        mail.pending = self.wanted.clone();
        mail.ready = None;
        wake.notify_one();
    }

    pub fn poll(&self) -> Option<Loaded> {
        self.shared.0.lock().unwrap().ready.take()
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        let (lock, wake) = &*self.shared;
        lock.lock().unwrap().stopping = true;
        wake.notify_one();
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}
