use crate::run;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Run {
        #[arg(short, long)]
        profile: Option<String>,

        #[arg(required = true, num_args = 1.., allow_hyphen_values = true)]
        command: Vec<String>,
    },

    New {
        name: String,
    },
}

pub fn cli_handler() {
    let args = Args::parse();

    match args.command {
        Commands::Run { profile, command } => {
            println!("Profile: {:?}", profile);
            println!("Command: {:?}", command);
            run::run(profile, command);
        }
        Commands::New { name } => {
            println!("Creating {}", name);
        }
    }
}
