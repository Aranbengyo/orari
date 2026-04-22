use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "Orari CLI")]
#[command(about = "Gestione turni e orari di lavoro", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Gestione lavoratori: Aggiunge un nuovo lavoratore
    WorkerAdd {
        /// Nome del lavoratore
        name: String,
        /// Ore di contratto (24, 30, 38)
        hours: u32,
    },
    /// Gestione lavoratori: Rimuove un lavoratore esistente tramite ID
    WorkerRemove {
        id: u32,
    },
    /// Gestione lavoratori: Lista di tutti i lavoratori
    WorkerList,
    /// Genera i turni settimanali
    ScheduleGenerate,
}
