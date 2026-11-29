//! CLI `uaifoot`: ferramental.
// host: a saida no terminal e o produto
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

mod cmd_sim;
mod cmd_validate;

const USAGE: &str = "uso:
  uaifoot pack build <dir> [-o <arquivo.uaipack>]
  uaifoot pack validate <arquivo.uaipack>
  uaifoot new --pack <arquivo.uaipack> [--seed <n>] --out <save>
  uaifoot sim --save <save> (--days <n> | --until <aaaa-mm-dd>) [--threads <k>]";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [pack, build, dir] if pack == "pack" && build == "build" => {
            cmd_validate::build(Path::new(dir), None)
        }
        [pack, build, dir, flag, out] if pack == "pack" && build == "build" && flag == "-o" => {
            cmd_validate::build(Path::new(dir), Some(Path::new(out)))
        }
        [pack, validate, file] if pack == "pack" && validate == "validate" => {
            cmd_validate::validate(Path::new(file))
        }
        [new, rest @ ..] if new == "new" => match cmd_sim::parse_new(rest) {
            Some(args) => cmd_sim::new(args),
            None => return usage(),
        },
        [sim, rest @ ..] if sim == "sim" => match cmd_sim::parse_sim(rest) {
            Some(args) => cmd_sim::sim(args),
            None => return usage(),
        },
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erro: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
