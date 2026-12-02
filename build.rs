use cargo_lock::Lockfile;

/// sets json-schema-rs library version from Cargo.lock as environment variable
fn main() {
    let lockfile = Lockfile::load("Cargo.lock").unwrap();
    let json_schema_rs = lockfile
        .packages
        .iter()
        .find(|p| p.name.as_str() == "json-schema-rs");
    if let Some(json_schema_rs) = json_schema_rs {
        println!(
            "cargo:rustc-env=JSON_SCHEMA_RS_VERSION={}",
            json_schema_rs.version
        );
    }
}
