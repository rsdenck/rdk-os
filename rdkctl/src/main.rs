//! main.rs — CLI `rdkctl diagnose boot`.
//!
//! Comando somente leitura. Recebe um caminho de log serial e exibe o estado
//! do boot, as etapas observadas e uma explicação com referências às evidências.
//!
//! O provedor recebe eventos estruturados e devolve uma explicação.
//! Shell arbitrário, operações administrativas, MCP, memória persistente e
//! desktop ficam fora deste marco.

use clap::{Parser, Subcommand};
use rdkctl::diagnose::{print_example, render_diagnosis, run_diagnosis};
use rdkctl::provider::MockProvider;
use std::process::exit;

#[derive(Parser, Debug)]
#[command(name = "rdkctl", version = "0.1.0", about = "RDK OS Control — diagnóstico de boot")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Diagnostica o estado do último boot a partir de um log serial.
    Diagnose {
        /// Subcomando fixo: boot.
        subcommand: String,

        /// Caminho para o arquivo de log serial (gerado por ./test-boot.sh).
        log_path: String,
    },

    /// Mostra um exemplo reproduzível de uso.
    Example,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Diagnose {
            subcommand,
            log_path,
        } => {
            if subcommand != "boot" {
                eprintln!("Erro: subcomando desconhecido '{subcommand}'. Use: rdkctl diagnose boot <log>");
                exit(2);
            }

            let provider = MockProvider::new();
            match run_diagnosis(&log_path, &provider) {
                Ok(diag) => {
                    if let Err(e) = render_diagnosis(&diag, &mut std::io::stdout()) {
                        eprintln!("Erro ao renderizar diagnóstico: {e}");
                        exit(1);
                    }
                    // Código de saída baseado no estado do boot.
                    match diag.state {
                        rdkctl::events::BootState::Completed => exit(0),
                        rdkctl::events::BootState::Failed { .. } => exit(1),
                        rdkctl::events::BootState::Incomplete => exit(1),
                        rdkctl::events::BootState::Inconclusive => exit(1),
                    }
                }
                Err(e) => {
                    eprintln!("Erro: {e}");
                    exit(1);
                }
            }
        }
        Commands::Example => {
            print_example();
        }
    }
}
