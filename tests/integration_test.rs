//! Integration tests for SigmaOS-tools-sql-ds.

use sigmaos_tools_sql_ds_lib::Component;

#[test]
fn component_initialises_and_runs() {
    let mut c = Component::new();
    c.init().expect("init should succeed");
    c.run().expect("run should succeed after init");
}
