use rand::seq::SliceRandom;

use crate::models::{DaySchedule, Shift, WeeklySchedule, Worker};

pub fn generate_schedule(workers: &[Worker]) -> WeeklySchedule {
    let mut rng = rand::rng();

    // 1. Assegna giorni liberi
    // Requisiti:
    // - Almeno 1 lavoratore a riposo per ogni giorno (se abbiamo abbastanza lavoratori)
    // - Max 1 sabato (5), Max 1 domenica (6)
    // - Max 2 dal lunedì al venerdì (se <= 12 lavoratori).
    //   Se abbiamo fino a 14 lavoratori, il limite feriale viene alzato matematicamente.

    let mut day_off_counts = vec![0; 7];
    let mut worker_days_off = vec![0; workers.len()];

    let max_feriali = if workers.len() > 12 {
        ((workers.len() - 2) as f32 / 5.0).ceil() as usize
    } else {
        2
    };

    // Prima passata: assegniamo un giorno per ogni giorno della settimana
    let mut guaranteed_days: Vec<usize> = (0..7).collect();
    guaranteed_days.shuffle(&mut rng);

    for i in 0..workers.len() {
        if !guaranteed_days.is_empty() {
            // Riempiamo tutti i giorni per garantire il minimo di 1
            let day = guaranteed_days.pop().unwrap();
            worker_days_off[i] = day;
            day_off_counts[day] += 1;
        } else {
            let mut available_days = vec![0, 1, 2, 3, 4, 5, 6];
            available_days.shuffle(&mut rng);
            let mut picked_day = 0;
            let mut found = false;

            for &day in &available_days {
                if day == 5 && day_off_counts[5] >= 1 {
                    continue;
                }
                if day == 6 && day_off_counts[6] >= 1 {
                    continue;
                }
                if day < 5 && day_off_counts[day] >= max_feriali {
                    continue;
                }
                picked_day = day;
                found = true;
                break;
            }

            // Failsafe in caso non si trovi un giorno (limiti saturati)
            if !found {
                picked_day = available_days[0];
            }

            worker_days_off[i] = picked_day;
            day_off_counts[picked_day] += 1;
        }
    }

    // 2. Determina i turni (ore) per ogni lavoratore
    let mut worker_daily_hours = vec![vec![0; 7]; workers.len()];

    for (i, worker) in workers.iter().enumerate() {
        let day_off = worker_days_off[i];
        let mut work_days: Vec<usize> = (0..7).filter(|&d| d != day_off).collect();
        work_days.shuffle(&mut rng);

        match worker.hours {
            38 => {
                // 5 giorni da 6h, 1 giorno da 8h
                worker_daily_hours[i][work_days[0]] = 8;
                for j in 1..6 {
                    worker_daily_hours[i][work_days[j]] = 6;
                }
            }
            30 => {
                // 6 giorni da 5h
                for j in 0..6 {
                    worker_daily_hours[i][work_days[j]] = 5;
                }
            }
            _ => {
                // 24 or other
                // 6 giorni da 4h
                for j in 0..6 {
                    worker_daily_hours[i][work_days[j]] = 4;
                }
            }
        }
    }

    // 3. Genera i turni esatti per ogni giorno
    let day_names = [
        "Lunedì",
        "Martedì",
        "Mercoledì",
        "Giovedì",
        "Venerdì",
        "Sabato",
        "Domenica",
    ];
    let mut weekly_days = Vec::new();

    for day in 0..7 {
        let mut day_shifts = Vec::new();

        let mut working_today = Vec::new();
        for (i, worker) in workers.iter().enumerate() {
            let hours = worker_daily_hours[i][day];
            if hours > 0 {
                working_today.push((worker, hours));
            } else {
                day_shifts.push(Shift {
                    worker_id: worker.id,
                    start: 0,
                    end: 0,
                    working_hours: 0,
                    is_day_off: true,
                });
            }
        }

        // Randomizziamo l'ordine dei lavoratori per variare chi fa apertura/chiusura
        working_today.shuffle(&mut rng);

        let num_working = working_today.len();

        for (idx, (worker, w_hours)) in working_today.into_iter().enumerate() {
            // Regola della pausa: se le ore consecutive (working_hours) sono > 7, pausa di 1h
            let clock_duration = if w_hours > 7 { w_hours + 1 } else { w_hours };

            let min_start = 6;
            let max_start = 21 - clock_duration;

            // Distribuiamo gli orari di inizio in base all'indice
            let start = if num_working > 1 {
                min_start + (max_start - min_start) * (idx as u32) / ((num_working - 1) as u32)
            } else {
                min_start
            };

            let end = start + clock_duration;

            day_shifts.push(Shift {
                worker_id: worker.id,
                start,
                end,
                working_hours: w_hours,
                is_day_off: false,
            });
        }

        day_shifts.sort_by_key(|s| s.start);

        weekly_days.push(DaySchedule {
            day_name: day_names[day].to_string(),
            day_index: day,
            shifts: day_shifts,
        });
    }

    WeeklySchedule { days: weekly_days }
}
