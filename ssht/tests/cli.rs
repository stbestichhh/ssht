use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct ConfigHome(PathBuf);

impl ConfigHome {
    fn new() -> Self {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("ssht-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for ConfigHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ssht"))
        .args(args)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("APPDATA", home)
        .env("XDG_CONFIG_HOME", home)
        .output()
        .unwrap()
}

#[test]
fn validates_saved_command_names_and_syntax() {
    let home = ConfigHome::new();
    assert!(run(&home.0, &["add", "prod", "--command", "ssh host"]).status.success());

    let duplicate = run(&home.0, &["add", "prod", "--command", "ssh other-host"]);
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("already exists"));

    let empty = run(&home.0, &["add", "empty", "--command", "  "]);
    assert!(String::from_utf8_lossy(&empty.stderr).contains("cannot be empty"));

    let malformed = run(&home.0, &["add", "broken", "--command", "ssh 'host"]);
    assert!(String::from_utf8_lossy(&malformed.stderr).contains("Invalid command syntax"));

    let saved = run(&home.0, &["show", "prod"]);
    assert!(String::from_utf8_lossy(&saved.stdout).contains("host"));
}

#[cfg(unix)]
#[test]
fn constructs_command_with_saved_and_forwarded_arguments() {
    let home = ConfigHome::new();
    let profile = "sh -c 'printf \"%s|%s\" \"$0\" \"$1\"' saved";
    assert!(run(&home.0, &["add", "prod", "--command", profile]).status.success());

    let output = run(&home.0, &["prod", "forwarded"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "saved|forwarded");
}
