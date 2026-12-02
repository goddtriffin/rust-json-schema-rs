use std::{
    collections::HashMap,
    io::{self, Write},
    process,
};

use json_schema_rs::{CompiledSchema, JsonSchemaSettings, Registry, Schema, SpecVersion};
use serde_json::{json, Value};

fn main() -> serde_json::Result<()> {
    let dialects = HashMap::from([
        (
            String::from("https://json-schema.org/draft/2020-12/schema"),
            SpecVersion::Draft202012,
        ),
        (
            String::from("https://json-schema.org/draft/2019-09/schema"),
            SpecVersion::Draft201909,
        ),
        (
            String::from("http://json-schema.org/draft-07/schema#"),
            SpecVersion::Draft07,
        ),
        (
            String::from("http://json-schema.org/draft-06/schema#"),
            SpecVersion::Draft06,
        ),
        (
            String::from("http://json-schema.org/draft-04/schema#"),
            SpecVersion::Draft04,
        ),
    ]);

    let mut started = false;
    let mut draft = SpecVersion::Draft202012;

    for line in io::stdin().lines() {
        let request: Value = serde_json::from_str(&line.expect("No input!"))?;
        match request["cmd"].as_str().expect("Bad command!") {
            "start" => {
                let osinfo = os_info::get();
                started = true;
                if request["version"] != 1 {
                    panic!("Not version 1!");
                }
                respond(&json!({
                    "version": 1,
                    "implementation": {
                        "language": "rust",
                        "name": "json-schema-rs",
                        "version": env!("JSON_SCHEMA_RS_VERSION"),
                        "homepage": "https://github.com/goddtriffin/json-schema-rs",
                        "documentation": "https://docs.rs/json-schema-rs",
                        "issues": "https://github.com/goddtriffin/json-schema-rs/issues",
                        "source": "https://github.com/goddtriffin/json-schema-rs",
                        "dialects": [
                            "https://json-schema.org/draft/2020-12/schema",
                            "https://json-schema.org/draft/2019-09/schema",
                            "http://json-schema.org/draft-07/schema#",
                            "http://json-schema.org/draft-06/schema#",
                            "http://json-schema.org/draft-04/schema#",
                        ],
                        "os": osinfo.os_type(),
                        "os_version": osinfo.version().to_string(),
                        "language_version": rustc_version_runtime::version().to_string(),
                    },
                }));
            }
            "dialect" => {
                if !started {
                    panic!("Not started!");
                }
                let dialect = request["dialect"].as_str().expect("Bad dialect!");
                draft = *dialects.get(dialect).expect("No such draft!");
                respond(&json!({ "ok": true }));
            }
            "run" => {
                if !started {
                    panic!("Not started!");
                }
                let seq = &request["seq"];
                let case = &request["case"];
                let tests = case["tests"].as_array().expect("Invalid tests!");

                if let Some(output) = request["output"].as_str() {
                    if output != "flag" {
                        let results = tests
                            .iter()
                            .map(|_| {
                                json!({
                                    "skipped": true,
                                    "message": format!("unsupported output format {output}"),
                                })
                            })
                            .collect::<Vec<_>>();
                        respond(&json!({ "seq": seq, "results": results }));
                        continue;
                    }
                }

                let settings = JsonSchemaSettings::builder()
                    .default_spec_version(draft)
                    .build();
                let schema = match Schema::new_from_serde_value(&case["schema"], &settings) {
                    Ok(schema) => schema,
                    Err(error) => {
                        errored(seq, &error);
                        continue;
                    }
                };
                let mut builder = Registry::builder().settings(settings);
                if let Some(registry) = case["registry"].as_object() {
                    for (uri, document) in registry {
                        builder = builder.document(uri.clone(), document.clone());
                    }
                }
                let registry = match builder.build(&schema) {
                    Ok(registry) => registry,
                    Err(error) => {
                        errored(seq, &error);
                        continue;
                    }
                };
                let compiled = match CompiledSchema::new(&registry) {
                    Ok(compiled) => compiled,
                    Err(error) => {
                        errored(seq, &error);
                        continue;
                    }
                };
                let results = tests
                    .iter()
                    .map(|test| json!({ "valid": compiled.validate(&test["instance"]).is_ok() }))
                    .collect::<Vec<_>>();
                respond(&json!({ "seq": seq, "results": results }));
            }
            "stop" => {
                if !started {
                    panic!("Not started!");
                }
                process::exit(0);
            }
            _ => panic!("Unknown command"),
        }
    }
    Ok(())
}

fn respond(response: &Value) {
    println!("{response}");
    let _ = io::stdout().flush();
}

fn errored(seq: &Value, error: &impl std::fmt::Display) {
    respond(&json!({
        "seq": seq,
        "errored": true,
        "context": { "message": error.to_string() },
    }));
}
