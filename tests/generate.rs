#![cfg(feature = "server")]

use std::process::Command;

fn generate() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_observable-cafe"));
    command.env_clear().args([
        "generate",
        "--config",
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/empty.toml"),
    ]);
    command
}

fn history(args: &[&str]) -> String {
    let output = generate().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn moving_a_day_changes_only_the_timestamps() {
    let day = |start, seed| {
        history(&[
            "--preset",
            "types",
            "--start",
            start,
            "--duration",
            "10h",
            "--scrape-interval",
            "10s",
            "--seed",
            seed,
        ])
    };
    let winter = day("2026-12-30T08:00:00Z", "42");
    let summer = day("2026-07-01T08:00:00Z", "42");
    assert!(winter.contains("cafe_coffees_sold_total{drink=\"latte\"} 59 1798626600000\n"));
    assert_eq!(winter.lines().count(), summer.lines().count());
    for (a, b) in winter.lines().zip(summer.lines()) {
        let (reading, t) = a.rsplit_once(' ').unwrap();
        let (other, u) = b.rsplit_once(' ').unwrap();
        assert_eq!(reading, other);
        assert_eq!(
            t.parse::<i64>().unwrap() - u.parse::<i64>().unwrap(),
            182 * 86_400_000
        );
    }
    assert_ne!(winter, day("2026-12-30T08:00:00Z", "43"));
}

#[test]
fn more_scrapes_do_not_create_more_sales() {
    let samples = |interval| {
        history(&[
            "--preset",
            "samples",
            "--start",
            "1970-01-01T01:00:00.123+01:00",
            "--duration",
            "10m",
            "--scrape-interval",
            interval,
        ])
    };
    let fine = samples("10s");
    let coarse = samples("1m");
    assert!(fine.starts_with("cafe_coffees_sold_total 0 123\n"));
    assert!(fine.ends_with(" 590123\n"));
    assert_eq!(fine.lines().count(), 60);
    assert!(fine.lines().step_by(6).eq(coarse.lines()));
}

#[test]
fn invalid_intervals_are_rejected_before_writing_samples() {
    for interval in ["0s", "-5s", "10", "10ms", "4294967295h"] {
        let output = generate()
            .args([
                "--start",
                "2026-12-30T08:00:00Z",
                "--duration",
                "1m",
                "--scrape-interval",
                interval,
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
