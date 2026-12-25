mod args;
mod backend;
mod bootstrap_session;
mod commands;
mod dev;
mod endpoint;
mod output;
mod recipe;

use args::{Args, Command, SessionCommand};
use clap::Parser;
use commands::session::{AttachV8Args, LaunchArgs};
use injectra_core::{Certainty, ErrorKind, Phase, Result};
use serde_json::Value;
use std::process::ExitCode;

fn run(args: Args) -> Result<Value> {
    match args.command {
        Command::Prepare {
            app,
            output,
            data_mode,
        } => commands::page::prepare(app, output, data_mode),
        Command::Dev {
            artifact,
            bundle,
            target,
            acknowledge_unknown,
            reapply_on_reload,
        } => dev::run(
            &artifact,
            &bundle,
            target.as_deref(),
            acknowledge_unknown.as_deref(),
            reapply_on_reload,
        ),
        Command::Targets {
            endpoint,
            include_frames,
            wait_ms,
            url_exact,
            url_prefix,
            url_glob,
            url_exclude_globs,
            title_exact,
            title_contains,
            title_glob,
            context,
            ignore_case,
        } => commands::page::targets(
            endpoint,
            include_frames,
            wait_ms,
            commands::page::TargetFilterArgs {
                url_exact,
                url_prefix,
                url_glob,
                url_exclude_globs,
                title_exact,
                title_contains,
                title_glob,
                context,
                ignore_case,
            },
        ),
        Command::Preload {
            endpoint,
            target,
            bundle,
            skip_initial_apply,
            remove_on_exit,
            duration_ms,
            ready_file,
        } => commands::page::preload(
            endpoint,
            target,
            bundle,
            skip_initial_apply,
            remove_on_exit,
            duration_ms,
            ready_file,
        ),
        Command::Apply {
            endpoint,
            target,
            bundle,
            acknowledge_unknown,
        } => commands::page::apply(endpoint, target, bundle, acknowledge_unknown),
        Command::Remove {
            endpoint,
            target,
            id,
            acknowledge_unknown,
        } => commands::page::remove(endpoint, target, id, acknowledge_unknown),
        Command::List { endpoint, target } => commands::page::list(endpoint, target),
        Command::Eval {
            endpoint,
            target,
            expression,
            file,
            acknowledge_unknown,
        } => commands::page::eval(endpoint, target, expression, file, acknowledge_unknown),
        Command::InspectApp { app, port } => Ok(serde_json::to_value(injectra_hosts::inspect_app(
            &app, port,
        )?)
        .expect("inspection report serializes")),
        Command::LaunchPlan { app, port } => Ok(serde_json::to_value(injectra_hosts::launch_plan(
            &app, port,
        )?)
        .expect("launch plan serializes")),
        Command::Session { action } => match action {
            SessionCommand::Discover { app, pid } => commands::session::discover(app, pid),
            SessionCommand::Wait {
                app,
                pid,
                stage,
                wait_ms,
                poll_ms,
            } => commands::session::wait(app, pid, stage, wait_ms, poll_ms),
            SessionCommand::Launch {
                app,
                gadget,
                route,
                launcher,
                port,
                user_data_dir,
                wait_ms,
                output,
                args,
            } => commands::session::launch(LaunchArgs {
                app,
                gadget,
                route,
                launcher,
                port,
                user_data_dir,
                wait_ms,
                output,
                args,
            }),
            SessionCommand::Register {
                state,
                output,
                route,
            } => commands::session::register(state, output, route),
            SessionCommand::Verify { session, route } => commands::session::verify(session, route),
            SessionCommand::AttachV8 {
                app,
                pid,
                exe,
                started,
                module,
                bootstrap_output,
                source_file,
            } => commands::session::attach_v8(AttachV8Args {
                app,
                pid,
                exe,
                started,
                module,
                bootstrap_output,
                source_file,
            }),
        },
        Command::Recipe { action } => recipe::run(action),
    }
}

fn main() -> ExitCode {
    let machine = output::has_machine_flag(std::env::args_os());
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(clap_err) => {
            if !clap_err.use_stderr() {
                let _ = clap_err.print();
                return ExitCode::SUCCESS;
            }
            if machine {
                let envelope = output::machine_error_envelope(
                    ErrorKind::InvalidInput,
                    Phase::Prepare,
                    Certainty::NotExecuted,
                    clap_err.to_string().trim_end(),
                    Vec::new(),
                );
                output::print_single_line(&envelope);
            } else {
                let _ = clap_err.print();
            }
            return ExitCode::from(2);
        }
    };
    let use_machine = args.machine;
    match run(args) {
        Ok(value) => {
            if use_machine {
                output::print_single_line(&output::machine_ok_envelope(value));
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).expect("JSON value serializes")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            if use_machine {
                output::print_single_line(&output::format_machine_error(&error));
                output::machine_exit_code(error.certainty)
            } else {
                eprintln!("injectra: {error}");
                ExitCode::FAILURE
            }
        }
    }
}
