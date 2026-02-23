use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
enum Action {
    Add { description: String },
    List,
    Done { id: usize },
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    action: Action,
}

#[derive(Debug)]
enum TaskStatus {
    Todo,
    Done,
}

#[derive(Debug)]
struct Task {
    id: usize,
    description: String,
    status: TaskStatus,
}

fn main() {
    let args = Args::parse();

    match args.action {
        Action::Add { description } => println!("desc is {}", description),
        Action::List => println!("List"),
        Action::Done { id } => println!("Task {} is done", id),
    }
}
