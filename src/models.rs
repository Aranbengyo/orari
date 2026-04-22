use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Worker {
    pub id: u32,
    pub name: String,
    pub hours: u32, // 24, 30, 38
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Shift {
    pub worker_id: u32,
    pub start: u32, // e.g., 6 for 06:00
    pub end: u32,   // e.g., 14 for 14:00
    pub working_hours: u32, // Effective working hours (e.g., 8, but clock duration is 9 because of 1h break)
    pub is_day_off: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DaySchedule {
    pub day_name: String, // "Lunedì", "Martedì", etc.
    pub day_index: usize, // 0 to 6
    pub shifts: Vec<Shift>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WeeklySchedule {
    pub days: Vec<DaySchedule>,
}
