use assert_cmd::cargo::cargo_bin_cmd;
use predicates::{prelude::PredicateBooleanExt, str::contains};

#[test]
fn sync_help_does_not_print_api_key() {
    cargo_bin_cmd!()
        .args(["sync", "--help"])
        .env("ASPHALT_API_KEY", "super-secret-key")
        .assert()
        .success()
        .stdout(contains("ASPHALT_API_KEY"))
        .stdout(contains("super-secret-key").not());
}
