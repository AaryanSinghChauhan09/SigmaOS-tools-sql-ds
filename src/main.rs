#![forbid(unsafe_code)]
//! SigmaOS-tools-sql-ds — aggregate query builder CLI.
//!
//! Commands:
//!   build <table> [--group a,b] [--agg alias:FUNC:col ...]
//!         [--having EXPR] [--limit N]
//!   funcs                     list aggregate function names

use std::process::ExitCode;
use tools_sql_ds::{AggFunc, AggQuery};

fn parse_func(s: &str) -> Result<AggFunc, String> {
    match s.to_ascii_uppercase().as_str() {
        "SUM" => Ok(AggFunc::Sum),
        "AVG" => Ok(AggFunc::Avg),
        "COUNT" => Ok(AggFunc::Count),
        "MIN" => Ok(AggFunc::Min),
        "MAX" => Ok(AggFunc::Max),
        "STDDEV" => Ok(AggFunc::StdDev),
        _ => Err(format!("unknown agg func: {s}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sql-ds build <table> [--group a,b] [--agg alias:FUNC:col] [--having E] [--limit N] | funcs");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "funcs" => {
            for f in [
                AggFunc::Sum,
                AggFunc::Avg,
                AggFunc::Count,
                AggFunc::Min,
                AggFunc::Max,
                AggFunc::StdDev,
            ] {
                println!("{}", f.sql_name());
            }
            ExitCode::SUCCESS
        }
        "build" => {
            let Some(table) = args.get(1) else {
                eprintln!("usage: sql-ds build <table> ...");
                return ExitCode::from(2);
            };
            let mut q = AggQuery::new(table);
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--group" => {
                        if let Some(cols) = args.get(i + 1) {
                            let refs: Vec<&str> = cols.split(',').map(|s| s.trim()).collect();
                            q = q.group_by(&refs);
                        }
                        i += 1;
                    }
                    "--agg" => {
                        let Some(spec) = args.get(i + 1) else {
                            eprintln!("--agg needs alias:FUNC:col");
                            return ExitCode::from(2);
                        };
                        let parts: Vec<&str> = spec.split(':').collect();
                        if parts.len() != 3 {
                            eprintln!("bad --agg spec: {spec}");
                            return ExitCode::from(2);
                        }
                        match parse_func(parts[1]) {
                            Ok(f) => {
                                q.aggregates
                                    .push((parts[0].to_string(), f, parts[2].to_string()))
                            }
                            Err(e) => {
                                eprintln!("{e}");
                                return ExitCode::FAILURE;
                            }
                        }
                        i += 1;
                    }
                    "--having" => {
                        if let Some(h) = args.get(i + 1) {
                            q.having = Some(h.clone());
                        }
                        i += 1;
                    }
                    "--limit" => {
                        if let Some(n) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                            q = q.limit(n);
                        }
                        i += 1;
                    }
                    other => {
                        eprintln!("unexpected arg: {other}");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            println!("{}", q.build());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
