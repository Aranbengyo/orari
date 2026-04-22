use crate::models::Worker;
use std::fs;

const STORE_PATH: &str = "workers.json";

pub fn load_workers() -> Vec<Worker> {
    if let Ok(data) = fs::read_to_string(STORE_PATH) {
        if let Ok(workers) = serde_json::from_str(&data) {
            return workers;
        }
    }

    // Default workers if file doesn't exist or is invalid
    let default_workers = vec![
        Worker {
            id: 1,
            name: "Mario".to_string(),
            hours: 38,
        },
        Worker {
            id: 2,
            name: "Luigi".to_string(),
            hours: 38,
        },
        Worker {
            id: 3,
            name: "Giovanna".to_string(),
            hours: 38,
        },
        Worker {
            id: 4,
            name: "Anna".to_string(),
            hours: 38,
        },
        Worker {
            id: 5,
            name: "Paolo".to_string(),
            hours: 30,
        },
        Worker {
            id: 6,
            name: "Francesca".to_string(),
            hours: 30,
        },
        Worker {
            id: 7,
            name: "Luca".to_string(),
            hours: 30,
        },
        Worker {
            id: 8,
            name: "Marco".to_string(),
            hours: 24,
        },
        Worker {
            id: 9,
            name: "Elena".to_string(),
            hours: 24,
        },
        Worker {
            id: 10,
            name: "Chiara".to_string(),
            hours: 24,
        },
    ];

    save_workers(&default_workers);
    default_workers
}

pub fn save_workers(workers: &Vec<Worker>) {
    if let Ok(data) = serde_json::to_string_pretty(workers) {
        let _ = fs::write(STORE_PATH, data);
    }
}

pub fn get_next_id(workers: &[Worker]) -> u32 {
    workers.iter().map(|w| w.id).max().unwrap_or(0) + 1
}
