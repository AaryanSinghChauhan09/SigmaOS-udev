#![forbid(unsafe_code)]
#![deny(clippy::all)]

use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use sigmaos_udev::{evaluate_rules, parse_rules, Uevent};

fn print_usage() {
    println!(
        "sigmaos-udev — SigmaOS device event processor & rules engine\n\n\
         USAGE:\n\
           sigmaos-udev parse-uevent [--json] <file|->\n\
           sigmaos-udev check-rules <rules-file>\n\
           sigmaos-udev eval --rules <rules-file> [--json] <uevent-file|->\n\
           sigmaos-udev --help"
    );
}

fn read_input(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("failed to read stdin: {e}"))?;
        Ok(buf)
    } else {
        fs::read_to_string(path).map_err(|e| format!("failed to read '{path}': {e}"))
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn run(args: &[String]) -> Result<(), String> {
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print_usage();
        return Ok(());
    }

    match args[0].as_str() {
        "parse-uevent" => {
            let mut json = false;
            let mut target = None;
            for arg in &args[1..] {
                if arg == "--json" {
                    json = true;
                } else if target.is_none() {
                    target = Some(arg.as_str());
                } else {
                    return Err(format!("unexpected argument '{arg}'"));
                }
            }
            let path = target.ok_or_else(|| "missing uevent input path".to_string())?;
            let raw = read_input(path)?;
            let ev = Uevent::parse(&raw).map_err(|e| e.to_string())?;
            if json {
                let devname = ev
                    .devname
                    .as_deref()
                    .map(json_escape)
                    .unwrap_or_else(|| "null".to_string());
                println!(
                    "{{\"action\":{},\"devpath\":{},\"subsystem\":{},\"devname\":{}}}",
                    json_escape(&ev.action),
                    json_escape(&ev.devpath),
                    json_escape(&ev.subsystem),
                    devname
                );
            } else {
                println!(
                    "action={} subsystem={} devpath={} devname={}",
                    ev.action,
                    ev.subsystem,
                    ev.devpath,
                    ev.devname.as_deref().unwrap_or("-")
                );
            }
            Ok(())
        }
        "check-rules" => {
            let path = args
                .get(1)
                .ok_or_else(|| "missing rules file path".to_string())?;
            if args.len() > 2 {
                return Err(format!("unexpected argument '{}'", args[2]));
            }
            let raw = read_input(path)?;
            let rules = parse_rules(&raw).map_err(|e| e.to_string())?;
            println!("ok: {} rule(s) parsed cleanly", rules.len());
            Ok(())
        }
        "eval" => {
            let mut rules_path: Option<&str> = None;
            let mut json = false;
            let mut event_path: Option<&str> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--rules" => {
                        i += 1;
                        rules_path = args.get(i).map(String::as_str);
                        if rules_path.is_none() {
                            return Err("missing value for --rules".to_string());
                        }
                    }
                    "--json" => json = true,
                    other if event_path.is_none() => event_path = Some(other),
                    other => return Err(format!("unexpected argument '{other}'")),
                }
                i += 1;
            }
            let rpath = rules_path.ok_or_else(|| "missing --rules <file>".to_string())?;
            let epath = event_path.ok_or_else(|| "missing uevent input path".to_string())?;
            let rules = parse_rules(&read_input(rpath)?).map_err(|e| e.to_string())?;
            let event = Uevent::parse(&read_input(epath)?).map_err(|e| e.to_string())?;
            let res = evaluate_rules(&rules, &event);
            if json {
                let name = res
                    .name
                    .as_deref()
                    .map(json_escape)
                    .unwrap_or_else(|| "null".to_string());
                let syms: Vec<String> = res.symlinks.iter().map(|s| json_escape(s)).collect();
                println!(
                    "{{\"name\":{},\"symlinks\":[{}],\"matched_lines\":{:?}}}",
                    name,
                    syms.join(","),
                    res.matched_lines
                );
            } else {
                println!(
                    "name={} symlinks=[{}] matched_lines={:?}",
                    res.name.as_deref().unwrap_or("-"),
                    res.symlinks.join(","),
                    res.matched_lines
                );
            }
            Ok(())
        }
        other => Err(format!("unknown subcommand '{other}'")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
