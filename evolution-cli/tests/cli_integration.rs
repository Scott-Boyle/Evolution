use assert_cmd::Command;
use predicates::str::contains;
use tempfile::tempdir;

#[test]
fn cli_writes_periodic_snapshots() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempdir()?;
    let mut cmd = Command::cargo_bin("evolution-cli")?;
    cmd.arg("--out")
        .arg(temp.path())
        .arg("--seed")
        .arg("42")
        .arg("--steps")
        .arg("5")
        .arg("--snapshot-interval")
        .arg("2");
    cmd.assert().success().stdout(contains("timed snapshots"));

    assert!(temp.path().join("manifest.json").exists());
    assert!(temp.path().join("snapshots_0002/snapshots.csv").exists());
    assert!(temp
        .path()
        .join("snapshots_0004/snapshots.parquet")
        .exists());
    assert!(temp
        .path()
        .join("snapshots_0005/snapshots.parquet")
        .exists());
    assert!(temp.path().join("events.parquet").exists());
    assert!(temp.path().join("aggregates.parquet").exists());
    Ok(())
}

#[test]
fn cli_snapshot_csv_includes_state_columns() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempdir()?;
    let mut cmd = Command::cargo_bin("evolution-cli")?;
    cmd.arg("--out")
        .arg(temp.path())
        .arg("--seed")
        .arg("123")
        .arg("--steps")
        .arg("1")
        .arg("--snapshot-interval")
        .arg("1");
    cmd.assert().success().stdout(contains("timed snapshots"));

    let csv_path = temp.path().join("snapshots_0001/snapshots.csv");
    assert!(csv_path.exists());

    let contents = std::fs::read_to_string(csv_path)?;
    assert!(contents.contains("id,x,y,z,state0,state1,energy,alive"));
    assert!(contents.lines().skip(1).next().is_some());
    Ok(())
}

#[test]
fn cli_and_visualizer_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempdir()?;
    let mut cmd = Command::cargo_bin("evolution-cli")?;
    cmd.arg("--out")
        .arg(temp.path())
        .arg("--seed")
        .arg("42")
        .arg("--steps")
        .arg("1")
        .arg("--snapshot-interval")
        .arg("1");
    cmd.assert().success().stdout(contains("timed snapshots"));

    let snapshot_dir = temp.path().join("snapshots_0001");
    assert!(snapshot_dir.exists());
    assert!(snapshot_dir.join("snapshots.csv").exists());

    // Build the visualizer package in case it has changed since the CLI package was compiled.
    let build_status = std::process::Command::new("cargo")
        .arg("build")
        .arg("-p")
        .arg("evolution-visualizer")
        .status()?;
    assert!(
        build_status.success(),
        "Failed to build evolution-visualizer"
    );

    let snapshot_path = snapshot_dir.join("snapshots.csv");
    assert!(snapshot_path.exists());

    let mut vis_cmd = Command::cargo_bin("evolution-visualizer")?;
    vis_cmd.arg(snapshot_path);
    vis_cmd
        .assert()
        .success()
        .stdout(contains("Scatter export written"));

    let scatter_path = snapshot_dir.join("scatter.csv");
    assert!(scatter_path.exists());

    let contents = std::fs::read_to_string(scatter_path)?;
    assert!(contents.contains("x,y,state0,state1,alive"));
    Ok(())
}
