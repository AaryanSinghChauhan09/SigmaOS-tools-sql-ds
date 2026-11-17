//! SigmaOS-tools-sql-ds — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_tools_sql_ds_lib::Component;

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-tools-sql-ds: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-tools-sql-ds: ok");
}
