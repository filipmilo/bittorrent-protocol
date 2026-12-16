use std::fs::OpenOptions;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;
use std::time::SystemTime;

use clap::Parser;

use cli::{APP_NAME, Cli, Command, DownloadArgs, StatusArgs, state_dir_from_env};
use protocol::download_task::DownloadTask;

mod cli;
mod protocol;
mod status;
mod tui;

#[tokio::main]
async fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Download(args) => download(args).await,
        Command::Status(args) => show_status(args),
    };
    match result {
        Ok(exit_code) => exit_code,
        Err(message) => {
            let message = message.replace('\r', "\\r").replace('\n', "\\n");
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn show_status(args: StatusArgs) -> Result<ExitCode, String> {
    let state_dir = state_dir_from_env(args.state_dir)?;
    let states = status::load_all(&state_dir)
        .into_iter()
        .filter(|state| {
            args.query
                .as_deref()
                .is_none_or(|query| status::matches(state, query))
        })
        .collect::<Vec<_>>();

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&states).map_err(|error| error.to_string())?
        );
    } else if states.is_empty() {
        println!("no downloads found in {}", state_dir.display());
    } else {
        print!("{}", status::render_table(&states, SystemTime::now()));
    }
    Ok(ExitCode::SUCCESS)
}

async fn download(args: DownloadArgs) -> Result<ExitCode, String> {
    let state_dir = state_dir_from_env(args.state_dir.clone())?;
    let _log_guard = init_logging(&log_path(&args, &state_dir))?;

    let prepared = DownloadTask::prepare(&args, &state_dir)?;

    color_eyre::install().map_err(|error| error.to_string())?;
    let (progress_tx, progress_rx) = std::sync::mpsc::channel::<tui::ProgressEvent>();
    let mut terminal = ratatui::try_init().map_err(|error| error.to_string())?;
    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let task = tokio::spawn(prepared.run(progress_tx, shutdown_rx));
    let outcome = tui::app::App::new(progress_rx, Instant::now()).run(&mut terminal);
    ratatui::restore();
    let _ = shutdown_tx.send(true);
    task.await.map_err(|error| error.to_string())?;

    let summary = outcome.map_err(|error| error.to_string())?;
    summary.lines().iter().for_each(|line| println!("{line}"));

    Ok(if summary.reason.is_failure() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn log_path(args: &DownloadArgs, state_dir: &Path) -> std::path::PathBuf {
    args.log_file
        .clone()
        .unwrap_or_else(|| state_dir.join(format!("{APP_NAME}.log")))
}

fn init_logging(path: &Path) -> Result<tracing_appender::non_blocking::WorkerGuard, String> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| format!("cannot open log file {}: {error}", path.display()))?;

    let (writer, guard) = tracing_appender::non_blocking(file);
    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .try_init()
        .map_err(|error| format!("cannot start logging: {error}"))?;

    Ok(guard)
}
