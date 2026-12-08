use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::{TempDir, tempdir};

const MAIN: &str = "#let data = json(bytes(sys.inputs.data))\n\nHello #data.name\n";
const REQUIRED_NAME: &str = "schemaVersion: v1\nrequest:\n  body:\n    type: object\n    properties:\n      name:\n        type: string\n        required: true\n";
const DEFAULT_NAME: &str = "schemaVersion: v1\nrequest:\n  body:\n    type: object\n    properties:\n      name:\n        type: string\n        default: World\n";

fn typrest_command(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_typrest"));
    command.env_remove("RUST_LOG").current_dir(root);
    command
}

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

/// A project with one `invoice` template.
fn project(main: &str, schema: &str) -> TempDir {
    let root = tempdir().unwrap();
    write(
        root.path(),
        "typrest.toml",
        "schema_version = \"v1\"\ntemplates_root = \"templates\"\n",
    );
    write(root.path(), "templates/invoice/main.typ", main);
    write(root.path(), "templates/invoice/schema.yml", schema);
    root
}

fn render(root: &Path, args: &[&str]) -> Output {
    typrest_command(root)
        .arg("render")
        .args(args)
        .args(["--color", "never"])
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(
        output.stderr.is_empty(),
        "stderr was: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn records(output: &Output) -> Vec<Value> {
    stdout(output)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn assert_pdf(path: &Path) {
    assert!(fs::read(path).unwrap().starts_with(b"%PDF"));
}

/// Runs in JSON mode, expects exit `1` with no output file, and returns the `render.failed` record.
fn failure(root: &Path, args: &[&str]) -> Value {
    let output = render(
        root,
        &[args, &["-o", "out.pdf", "--log-format", "json"]].concat(),
    );

    assert_eq!(output.status.code(), Some(1));
    assert!(!root.join("out.pdf").exists());
    let records = records(&output);
    let failed = records
        .iter()
        .filter(|record| record["event"] == "render.failed")
        .collect::<Vec<_>>();
    assert_eq!(failed.len(), 1, "records were: {records:#?}");
    assert_eq!(failed[0], records.last().unwrap());
    assert_eq!(failed[0]["level"], "ERROR");
    failed[0].clone()
}

#[test]
fn renders_a_payload_file_to_the_output_file() {
    let root = project(MAIN, REQUIRED_NAME);
    write(root.path(), "data/invoice.json", r#"{"name":"James"}"#);
    fs::create_dir(root.path().join("out")).unwrap();

    // Relative paths resolve from the current directory, not the project root.
    let output = render(
        &root.path().join("data"),
        &[
            "invoice",
            "--payload-file",
            "invoice.json",
            "--output",
            "../out/invoice.pdf",
        ],
    );

    assert!(output.status.success(), "{}", stdout(&output));
    assert_pdf(&root.path().join("out/invoice.pdf"));
    let stdout = stdout(&output);
    assert!(stdout.contains(" INFO rendered `invoice` to ../out/invoice.pdf ("));
    assert!(!stdout.contains("compiling template"));
}

#[test]
fn validates_an_inline_payload_against_the_schema() {
    let root = project(MAIN, REQUIRED_NAME);

    let failed = failure(root.path(), &["invoice", "--payload", "{}"]);
    assert_eq!(failed["error_kind"], "schema_validation_failed");
    assert!(failed.get("latency_ms").is_none());

    let output = render(
        root.path(),
        &[
            "invoice",
            "-o",
            "out.pdf",
            "--payload",
            r#"{"name":"James"}"#,
        ],
    );
    assert!(output.status.success(), "{}", stdout(&output));
    assert_pdf(&root.path().join("out.pdf"));
}

#[test]
fn logs_each_violation_with_its_path_and_never_the_payload() {
    let schema = "schemaVersion: v1\nrequest:\n  body:\n    type: object\n    properties:\n      name:\n        type: string\n        required: true\n      plan:\n        type: string\n        enum: [free]\n";
    let root = project(MAIN, schema);

    let output = render(
        root.path(),
        &[
            "invoice",
            "-o",
            "out.pdf",
            "--payload",
            r#"{"plan":"secret-value"}"#,
        ],
    );

    assert_eq!(output.status.code(), Some(1));
    let stdout = stdout(&output);
    assert!(
        stdout.contains("$.name: required field missing"),
        "{stdout}"
    );
    assert!(stdout.contains("$.plan: invalid enum value"), "{stdout}");
    assert!(!stdout.contains("secret-value"), "{stdout}");
}

#[test]
fn reads_the_payload_from_stdin() {
    let root = project(MAIN, REQUIRED_NAME);
    let mut child = typrest_command(root.path())
        .args(["render", "invoice", "-o", "out.pdf", "--payload-file", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(br#"{"name":"James"}"#)
        .unwrap();

    let output = child.wait_with_output().unwrap();

    assert!(output.status.success(), "{}", stdout(&output));
    assert_pdf(&root.path().join("out.pdf"));
}

#[test]
fn applies_schema_defaults_without_a_payload() {
    // The template fails to compile unless the default reaches it.
    let root = project(MAIN, DEFAULT_NAME);
    write(root.path(), "empty.json", "");

    for args in [vec![], vec!["--payload-file", "empty.json"]] {
        let output = render(
            root.path(),
            &[vec!["invoice", "-o", "out.pdf"], args].concat(),
        );

        assert!(output.status.success(), "{}", stdout(&output));
        assert_pdf(&root.path().join("out.pdf"));
    }
}

#[test]
fn renders_the_template_created_by_init() {
    let root = tempdir().unwrap();
    assert!(
        typrest_command(root.path())
            .arg("init")
            .status()
            .unwrap()
            .success()
    );

    let output = render(root.path(), &["hello-world", "-o", "hello.pdf"]);

    assert!(output.status.success(), "{}", stdout(&output));
    assert_pdf(&root.path().join("hello.pdf"));
}

#[test]
fn reports_input_failures_without_writing_output() {
    let root = project(MAIN, REQUIRED_NAME);
    write(root.path(), "broken.json", "{");
    let cases: [(&[&str], &str); 7] = [
        (
            &["invoice", "--payload-file", "broken.json"],
            "invalid_json",
        ),
        (&["invoice", "--payload", "{"], "invalid_json"),
        (&["invoice", "--payload", ""], "invalid_json"),
        (
            &["invoice", "--payload-file", "missing.json"],
            "payload_read_failed",
        ),
        (&["unknown"], "template_not_found"),
        (&["invoice", "--payload", "[]"], "schema_validation_failed"),
        (&["_shared"], "invalid_template_id"),
    ];

    for (args, error_kind) in cases {
        let failed = failure(root.path(), args);

        assert_eq!(failed["error_kind"], error_kind, "{args:?}");
        assert_eq!(
            failed.get("template").is_some(),
            error_kind != "invalid_template_id"
        );
    }
}

#[test]
fn suggests_the_right_id_for_a_misspelled_one() {
    let root = project(MAIN, DEFAULT_NAME);

    let failed = failure(root.path(), &["invocie"]);

    assert_eq!(failed["error_kind"], "template_not_found");
    let message = failed["message"].as_str().unwrap();
    assert!(message.contains("did you mean `invoice`?"), "{message}");
}

#[test]
fn nested_and_namespace_folders_are_not_templates() {
    let root = project(MAIN, DEFAULT_NAME);
    write(root.path(), "templates/invoice/partial/main.typ", "Partial");
    write(
        root.path(),
        "templates/financial/receipt/main.typ",
        "Receipt",
    );

    for template in ["invoice/partial", "financial"] {
        let failed = failure(root.path(), &[template]);

        assert_eq!(failed["error_kind"], "template_not_found", "{template}");
    }
}

#[test]
fn a_missing_output_directory_fails_before_compiling() {
    // Compiling would report `compilation_failed`.
    let root = project("#panic()", DEFAULT_NAME);

    let output = render(
        root.path(),
        &["invoice", "-o", "missing/out.pdf", "--log-format", "json"],
    );

    assert_eq!(output.status.code(), Some(1));
    let records = records(&output);
    assert_eq!(records.len(), 1, "records were: {records:#?}");
    assert_eq!(records[0]["error_kind"], "output_write_failed");
    assert!(!root.path().join("missing").exists());
}

#[test]
fn refuses_an_output_that_is_not_a_regular_file() {
    let root = project(MAIN, DEFAULT_NAME);
    fs::create_dir(root.path().join("target")).unwrap();

    let output = render(
        root.path(),
        &["invoice", "-o", "target", "--log-format", "json"],
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(records(&output)[0]["error_kind"], "output_write_failed");
}

#[test]
fn reports_load_and_prepare_failures() {
    let root = project(MAIN, "not a schema");
    let failed = failure(root.path(), &["invoice"]);
    assert_eq!(failed["error_kind"], "template_load_failed");

    let root = project("#import \"@local/thing:1.0.0\": value", DEFAULT_NAME);
    let failed = failure(root.path(), &["invoice"]);
    assert_eq!(failed["error_kind"], "template_prepare_failed");
}

#[test]
fn a_failed_render_keeps_the_existing_output_and_a_success_replaces_it() {
    let root = project("#let broken =", DEFAULT_NAME);
    write(root.path(), "out.pdf", "previous");

    let output = render(root.path(), &["invoice", "-o", "out.pdf"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(fs::read(root.path().join("out.pdf")).unwrap(), b"previous");
    let stdout = stdout(&output);
    assert!(stdout.contains("templates/invoice/main.typ"), "{stdout}");
    assert!(stdout.contains("#let broken ="), "{stdout}");
    assert!(
        stdout.contains("ERROR failed to render `invoice`: compilation_failed"),
        "{stdout}"
    );

    write(root.path(), "templates/invoice/main.typ", "Fixed");
    let output = render(root.path(), &["invoice", "-o", "out.pdf"]);

    assert!(output.status.success());
    assert_pdf(&root.path().join("out.pdf"));
    // No temporary file is left behind.
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
}

#[cfg(unix)]
#[test]
fn the_output_file_gets_ordinary_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let root = project(MAIN, DEFAULT_NAME);
    write(root.path(), "plain", "");

    let output = render(root.path(), &["invoice", "-o", "out.pdf"]);

    assert!(output.status.success());
    let mode = |name: &str| {
        fs::metadata(root.path().join(name))
            .unwrap()
            .permissions()
            .mode()
    };
    assert_eq!(mode("out.pdf"), mode("plain"));
}

#[test]
fn a_broken_unrelated_template_does_not_block_the_render() {
    let root = project(MAIN, DEFAULT_NAME);
    write(root.path(), "templates/broken/main.typ", "#let broken =");

    let output = render(root.path(), &["invoice", "-o", "out.pdf"]);

    assert!(output.status.success(), "{}", stdout(&output));
    assert_pdf(&root.path().join("out.pdf"));
}

#[test]
fn json_output_describes_the_render_and_its_warnings() {
    let root = project("<orphan>", DEFAULT_NAME);

    let output = render(
        root.path(),
        &["invoice", "-o", "out.pdf", "--log-format", "json"],
    );

    assert!(output.status.success());
    let records = records(&output);
    assert!(records.iter().any(|record| {
        record["event"] == "compiler.diagnostic"
            && record["context"] == "render"
            && record["stage"] == "compile"
            && record["level"] == "WARN"
    }));
    let completed = records.last().unwrap();
    assert_eq!(completed["event"], "render.completed");
    assert_eq!(completed["level"], "INFO");
    assert_eq!(completed["context"], "render");
    assert_eq!(completed["template"], "invoice");
    assert_eq!(completed["output"], "out.pdf");
    assert_eq!(completed["warning_count"], 1);
    assert!(completed["latency_ms"].is_number());
    assert_eq!(
        completed["pdf_size"].as_u64().unwrap(),
        fs::metadata(root.path().join("out.pdf")).unwrap().len()
    );
}

#[test]
fn usage_errors_exit_with_status_two() {
    let root = project(MAIN, DEFAULT_NAME);

    let output = render(root.path(), &["invoice", "-o", "-"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(!root.path().join("-").exists());
}
