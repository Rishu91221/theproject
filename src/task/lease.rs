use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct LeaseManager {
    leases: Mutex<HashMap<String, Instant>>,
    ttl: Duration,
}

impl LeaseManager {
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            leases: Mutex::new(HashMap::new()),
            ttl: Duration::from_secs(ttl_secs),
        }
    }

    pub fn acquire(&self, task_id: &str) -> bool {
        let mut leases = self.leases.lock().unwrap();
        if let Some(&expiry) = leases.get(task_id) {
            if Instant::now() < expiry {
                return false;
            }
        }
        leases.insert(task_id.to_string(), Instant::now() + self.ttl);
        true
    }

    pub fn release(&self, task_id: &str) {
        let mut leases = self.leases.lock().unwrap();
        leases.remove(task_id);
    }

    pub fn is_expired(&self, task_id: &str) -> bool {
        let leases = self.leases.lock().unwrap();
        match leases.get(task_id) {
            Some(&expiry) => Instant::now() > expiry,
            None => true,
        }
    }

    pub fn sweep(&self) -> Vec<String> {
        let mut leases = self.leases.lock().unwrap();
        let now = Instant::now();
        let expired: Vec<String> = leases
            .iter()
            .filter(|(_, &expiry)| now > expiry)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &expired {
            leases.remove(id);
        }
        expired
    }

    pub fn count(&self) -> usize {
        self.leases.lock().unwrap().len()
    }
}

impl Default for LeaseManager {
    fn default() -> Self {
        Self::new(300)
    }
}
