mod cli;
mod models;
mod scheduler;
mod store;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();
    
    let mut workers = store::load_workers();

    match &cli.command {
        Commands::WorkerAdd { name, hours } => {
            if *hours != 24 && *hours != 30 && *hours != 38 {
                println!("Errore: le ore di contratto devono essere 24, 30 o 38.");
                return;
            }
            let id = store::get_next_id(&workers);
            workers.push(models::Worker {
                id,
                name: name.clone(),
                hours: *hours,
            });
            store::save_workers(&workers);
            println!("Lavoratore {} ({}h) aggiunto con ID {}.", name, hours, id);
        }
        Commands::WorkerRemove { id } => {
            let initial_len = workers.len();
            workers.retain(|w| w.id != *id);
            if workers.len() < initial_len {
                store::save_workers(&workers);
                println!("Lavoratore con ID {} rimosso.", id);
            } else {
                println!("Nessun lavoratore trovato con ID {}.", id);
            }
        }
        Commands::WorkerList => {
            println!("--- Lista Lavoratori ---");
            if workers.is_empty() {
                println!("Nessun lavoratore presente.");
            } else {
                for w in &workers {
                    println!("[ID: {}] {} - {}h", w.id, w.name, w.hours);
                }
            }
            println!("------------------------");
        }
        Commands::ScheduleGenerate => {
            if workers.is_empty() {
                println!("Nessun lavoratore disponibile per generare i turni.");
                return;
            }
            
            println!("Generazione turni in corso...\n");
            let schedule = scheduler::generate_schedule(&workers);
            
            for day in schedule.days {
                println!("=== {} ===", day.day_name);
                for shift in day.shifts {
                    let worker_name = workers.iter().find(|w| w.id == shift.worker_id).map(|w| w.name.as_str()).unwrap_or("Sconosciuto");
                    if shift.is_day_off {
                        println!("  {} -> RIPOSO", worker_name);
                    } else {
                        let break_info = if shift.end - shift.start > shift.working_hours {
                            " (include 1h di pausa)"
                        } else {
                            ""
                        };
                        println!("  {}: {:02}:00 - {:02}:00 ({}h lavorative){}", worker_name, shift.start, shift.end, shift.working_hours, break_info);
                    }
                }
                println!();
            }
        }
    }
}
