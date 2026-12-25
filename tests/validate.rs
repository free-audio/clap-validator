#[test]
fn validate_clack_effect() {
    validate("clack-effect", TestType::ValidateOk);
}

#[test]
fn validate_clack_synth() {
    validate("clack-synth", TestType::ValidateOk);
}

/// Regression for free-audio/clap-validator#57: decline one mid-list rate, still process later rates.
#[test]
fn process_varying_sample_rates_continues_after_refusal() {
    let plugin_path = build_plugin("clack-rate-refusal");

    let output = std::process::Command::new("cargo")
        .args([
            "run",
            "--package",
            "clap-validator",
            "--",
            "validate",
            "--in-process",
            "--json",
            "--include",
            "^process-varying-sample-rates$",
            &plugin_path,
        ])
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "expected failed validation after 384 kHz refusal\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // JSON report body (no serde_json in integration tests — match the detail strings).
    assert!(
        stdout.contains("\"code\": \"failed\"") || stdout.contains("\"code\":\"failed\""),
        "expected failed status in JSON report\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("384000.0000 Hz"),
        "expected refused 384 kHz in details\nstdout:\n{stdout}"
    );
    // Later sweep rates after 384 kHz must still have been processed (the #57 gap).
    assert!(
        stdout.contains("12345.6780 Hz"),
        "expected later processed rate 12345.678 Hz (sweep continued)\nstdout:\n{stdout}"
    );
    assert!(
        stdout.contains("45678.9010 Hz"),
        "expected later processed rate 45678.901 Hz (sweep continued)\nstdout:\n{stdout}"
    );
    assert!(
        stdout.contains("123456.7800 Hz"),
        "expected later processed rate 123456.78 Hz (sweep continued)\nstdout:\n{stdout}"
    );
}

#[test]
fn fuzz_clack_effect() {
    validate("clack-effect", TestType::Fuzz);
}

#[test]
fn fuzz_clack_synth() {
    validate("clack-synth", TestType::Fuzz);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TestType {
    ValidateOk,
    ValidateFail,
    Fuzz,
}

fn build_plugin(package: &str) -> String {
    use std::fs::{copy, create_dir_all, write};
    use std::process::{Command, Stdio};

    let output = Command::new("cargo")
        .args(["build", "--package", package])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .unwrap();

    assert!(output.status.success(), "Cargo build failed for package '{}'", package);

    let dylib_path = if cfg!(target_os = "windows") {
        format!("target/debug/{}.dll", package.replace('-', "_"))
    } else if cfg!(target_os = "macos") {
        format!("target/debug/lib{}.dylib", package.replace('-', "_"))
    } else if cfg!(target_os = "linux") {
        format!("target/debug/lib{}.so", package.replace('-', "_"))
    } else {
        panic!("Unsupported operating system");
    };

    if cfg!(target_os = "macos") {
        let target_out = format!("target/debug/{}.clap", package);

        create_dir_all(format!("{}/Contents/MacOS", target_out)).unwrap();
        copy(&dylib_path, format!("{}/Contents/MacOS/{}", target_out, package)).unwrap();
        write(format!("{}/Contents/PkgInfo", target_out), "BNDL????").unwrap();
        write(
            format!("{}/Contents/Info.plist", target_out),
            format!(
                r#"
            <?xml version="1.0" encoding="UTF-8"?>
            <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
            <plist version="1.0">
            <dict>
                <key>CFBundleName</key>
                <string>{package}</string>
                <key>CFBundleExecutable</key>
                <string>{package}</string>
                <key>CFBundleIdentifier</key>
                <string>com.example.{package}</string>
                <key>CFBundleVersion</key>
                <string>1.0</string>
            </dict>
            </plist>
        "#
            ),
        )
        .unwrap();

        target_out
    } else {
        dylib_path
    }
}

/// Runs the validator on the specified package and checks that it behaves as expected.
fn validate(package: &str, test: TestType) {
    use std::process::{Command, Stdio};

    let plugin_path = build_plugin(package);

    match test {
        TestType::ValidateOk | TestType::ValidateFail => {
            let output = Command::new("cargo")
                .args([
                    "run",
                    "--package",
                    "clap-validator",
                    "--",
                    "validate",
                    "--only-failed",
                    &plugin_path,
                ])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .output()
                .unwrap();

            if test == TestType::ValidateFail {
                assert!(
                    !output.status.success(),
                    "Validation unexpectedly succeeded for '{}'",
                    package
                );
            } else {
                assert!(output.status.success(), "Validation failed for '{}'", package);
            }
        }

        TestType::Fuzz => {
            let output = Command::new("cargo")
                .args([
                    "run",
                    "--package",
                    "clap-validator",
                    "--",
                    "fuzz",
                    "-d",
                    "10s",
                    &plugin_path,
                ])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .output()
                .unwrap();

            assert!(output.status.success(), "Fuzzing failed for '{}'", package);
        }
    }
}
