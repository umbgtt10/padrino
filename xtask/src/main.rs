// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::deny_gate::DenyGate;
use serge4rust::gates::dry_gate::DryGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::stage::Stage;
use serge4rust::gates::stern_gate::SternGate;
use serge4rust::process::system_command_runner::SystemCommandRunner;
use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::args;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

const CORE_PACKAGE: &str = "padrino";
const XTASK_PACKAGE: &str = "xtask";
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "10";
const DENY_FETCH_ATTEMPTS: usize = 3;
const LIBRARY_CORE: &str = "core";
const LIBRARY_DIRECTORY: &str = "crates";

// Reading the real process argv and wiring the concrete runner are the two
// things no test can reach, so they are all this binary does.
fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("grip-braintax") => match grip_braintax() {
            Ok(()) => ExitCode::SUCCESS,
            Err(reason) => {
                eprintln!("grip-braintax: {reason}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask <stage2|grip-braintax>");
            ExitCode::FAILURE
        }
    }
}

// The library's crates under crates/ -- core, the one padrino publishes --
// scored as staged, for the commit-msg hook in .githooks/: given the message's
// file, the scores are written into it, above its trailers; given none, they
// are printed.
fn grip_braintax() -> Result<(), HookFailure> {
    let runner = SystemCommandRunner::new();
    ScoringHook::new(
        &runner,
        String::from(LIBRARY_DIRECTORY),
        vec![String::from(LIBRARY_CORE)],
    )
    .run(args().nth(2))
}

fn run_stage2() -> ExitCode {
    let manifest_path = workspace_manifest_path();
    let runner = SystemCommandRunner::new();

    // The house rules reach xtask as well, so the crate that runs the gates is
    // held to them too.
    let stern = SternGate::new(
        &runner,
        manifest_path.clone(),
        vec![String::from(CORE_PACKAGE), String::from(XTASK_PACKAGE)],
    );

    // Second, for the same reason stern4rust is first: removing a duplicate
    // moves code between files, which changes what the three behind it measure.
    // The library's source, what dry4rust.toml leaves in, against a baseline of
    // what was already duplicated when the gate arrived. The floor is
    // dry4rust's own default rather than the 25 the *4rust tools use: the
    // library is small types, and a higher floor would measure next to nothing.
    let root = workspace_root();
    let dry = DryGate::new(
        &runner,
        root.to_string_lossy().into_owned(),
        root.join(DRY_BASELINE).to_string_lossy().into_owned(),
        String::from(DRY_MIN_NODES),
    );

    // Last in stage 2: its advisories change without the code changing (see DenyGate).
    let deny = DenyGate::new(&runner, manifest_path, DENY_FETCH_ATTEMPTS);

    // CRAP, coverage, twin and iceberg measure the library's functions, and
    // the library has none yet: they join stage 2 with its first.
    let gates: Vec<&dyn Gate> = vec![&stern, &dry, &deny];

    match Stage::new(gates).run() {
        Ok(()) => {
            println!("\npadrino Stage 2 passed!");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn workspace_manifest_path() -> String {
    workspace_root()
        .join("Cargo.toml")
        .to_string_lossy()
        .into_owned()
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one directory below the workspace root")
        .to_path_buf()
}
