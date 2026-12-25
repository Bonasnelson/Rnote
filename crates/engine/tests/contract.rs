use rnotes_engine::contract::{Call, Events, Results, Scenario, Step};
use std::{collections::BTreeMap, fs, path::Path};
use ts_rs::{Config, TS};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn export(into: &Path) {
    let config = Config::new().with_out_dir(into);
    Call::export_all(&config).unwrap();
    Results::export_all(&config).unwrap();
    Events::export_all(&config).unwrap();
    Scenario::export_all(&config).unwrap();
}

fn files(dir: &Path) -> BTreeMap<String, String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let text = fs::read_to_string(entry.path())
                .unwrap()
                .replace("\r\n", "\n");
            (entry.file_name().into_string().unwrap(), text)
        })
        .collect()
}

#[test]
fn contract_types_are_current() {
    let committed = root().join("contract/types");
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        export(&committed);
    }
    let fresh = std::env::temp_dir().join(format!("rnotes-contract-{}", std::process::id()));
    export(&fresh);
    let (expected, actual) = (files(&fresh), files(&committed));
    fs::remove_dir_all(&fresh).unwrap();
    assert_eq!(expected, actual, "run: UPDATE_CONTRACT=1 cargo test");
}

#[test]
fn every_command_has_a_result_and_a_stub() {
    let call = fs::read_to_string(root().join("contract/types/Call.ts")).unwrap();
    let results = fs::read_to_string(root().join("contract/types/Results.ts")).unwrap();
    let stubs = fs::read_to_string(root().join("src-tauri/src/commands/mod.rs")).unwrap();
    let names: Vec<&str> = call
        .split("\"command\": \"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .collect();
    assert_eq!(names.len(), 66, "{names:?}");
    for name in names {
        assert!(
            results.contains(&format!("{name}: ")),
            "no result for {name}"
        );
        assert!(stubs.contains(&format!("fn {name}(")), "no stub for {name}");
    }
}

#[test]
fn scenarios_parse() {
    let all = files(&root().join("contract/scenarios"));
    assert!(!all.is_empty());
    for (file, text) in all {
        let scenario: Scenario =
            serde_json::from_str(&text).unwrap_or_else(|error| panic!("{file}: {error}"));
        let mut known = vec!["$FOLDER".to_owned()];
        for step in scenario.steps {
            let Step::Call {
                request, capture, ..
            } = step
            else {
                continue;
            };
            serde_json::from_value::<Call>(request.clone())
                .unwrap_or_else(|error| panic!("{file}: {error}: {request}"));
            for value in request["args"].as_object().into_iter().flatten() {
                if let Some(variable) = value.1.as_str().filter(|v| v.starts_with('$')) {
                    assert!(known.contains(&variable.to_owned()), "{file}: {variable}");
                }
            }
            known.extend(
                capture
                    .into_iter()
                    .flatten()
                    .map(|(name, _)| format!("${name}")),
            );
        }
    }
}
