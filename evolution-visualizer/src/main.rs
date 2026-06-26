use std::error::Error;
use std::fs::File;
use std::path::{Path, PathBuf};

use csv::ReaderBuilder;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SnapshotRow {
    #[allow(dead_code)]
    id: u64,
    x: f64,
    y: f64,
    z: f64,
    state0: f64,
    state1: f64,
    energy: f64,
    alive: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let run_root = std::env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new("runs/example_run").to_path_buf());

    process_run(&run_root)
}

fn process_run(run_root: &Path) -> Result<(), Box<dyn Error>> {
    let path = resolve_snapshot_path(run_root)?;
    let rows = read_snapshot_rows(&path)?;
    print_summary(&rows);

    let scatter_path = path.parent().unwrap().join("scatter.csv");
    write_scatter_csv(&scatter_path, &rows)?;
    println!("Scatter export written to {}", scatter_path.display());
    Ok(())
}

fn resolve_snapshot_path(run_root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    if run_root.is_file() {
        return Ok(run_root.to_path_buf());
    }

    let candidate_paths = [
        run_root.join("snapshots_0001").join("snapshots.csv"),
        run_root.join("snapshots.csv"),
    ];

    for path in &candidate_paths {
        if path.exists() {
            return Ok(path.to_path_buf());
        }
    }

    for entry in std::fs::read_dir(run_root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.file_name() == Some(std::ffi::OsStr::new("snapshots.csv")) {
            return Ok(path);
        }
        if path.is_dir() {
            let candidate = path.join("snapshots.csv");
            if candidate.exists() {
                return Ok(candidate);
            }
        }
    }

    fn search_dir(dir: &Path, depth: usize) -> Option<PathBuf> {
        if depth == 0 {
            return None;
        }
        for entry in std::fs::read_dir(dir).ok()? {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.is_file() && path.file_name() == Some(std::ffi::OsStr::new("snapshots.csv")) {
                return Some(path);
            }
            if path.is_dir() {
                if let Some(found) = search_dir(&path, depth - 1) {
                    return Some(found);
                }
            }
        }
        None
    }

    if let Some(found) = search_dir(run_root, 3) {
        return Ok(found);
    }

    Err(format!("No snapshot CSV found under {:?}", run_root).into())
}

fn read_snapshot_rows(path: &Path) -> Result<Vec<SnapshotRow>, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut reader = ReaderBuilder::new().has_headers(true).from_reader(file);
    let mut rows = Vec::new();

    for result in reader.deserialize() {
        rows.push(result?);
    }

    Ok(rows)
}

fn print_summary(rows: &[SnapshotRow]) {
    let mut total_agents = 0;
    let mut alive_agents = 0;
    let mut avg_state0 = 0.0;
    let mut avg_state1 = 0.0;
    let mut avg_energy = 0.0;
    let mut xmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    let mut zmin = f64::INFINITY;
    let mut zmax = f64::NEG_INFINITY;

    for row in rows {
        total_agents += 1;
        if row.alive {
            alive_agents += 1;
        }
        avg_state0 += row.state0;
        avg_state1 += row.state1;
        avg_energy += row.energy;
        xmin = xmin.min(row.x);
        xmax = xmax.max(row.x);
        ymin = ymin.min(row.y);
        ymax = ymax.max(row.y);
        zmin = zmin.min(row.z);
        zmax = zmax.max(row.z);
    }

    if total_agents > 0 {
        avg_state0 /= total_agents as f64;
        avg_state1 /= total_agents as f64;
        avg_energy /= total_agents as f64;
    }

    println!("Loaded {} agents", total_agents);
    println!("Alive agents: {}", alive_agents);
    println!("Average energy: {:.6}", avg_energy);
    println!("Average state0: {:.6}", avg_state0);
    println!("Average state1: {:.6}", avg_state1);
    println!(
        "Position bounds: x=[{:.3}, {:.3}], y=[{:.3}, {:.3}], z=[{:.3}, {:.3}]",
        xmin, xmax, ymin, ymax, zmin, zmax
    );
}

fn write_scatter_csv(path: &Path, rows: &[SnapshotRow]) -> Result<(), Box<dyn Error>> {
    let file = File::create(path)?;
    let mut writer = csv::Writer::from_writer(file);
    writer.write_record(&["x", "y", "state0", "state1", "alive"])?;

    for row in rows {
        writer.write_record(&[
            row.x.to_string(),
            row.y.to_string(),
            row.state0.to_string(),
            row.state1.to_string(),
            row.alive.to_string(),
        ])?;
    }

    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, File};
    use std::io::Write;
    use tempfile::tempdir;

    fn create_sample_snapshot_file(path: &Path) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(path)?;
        writeln!(file, "id,x,y,z,state0,state1,energy,alive")?;
        writeln!(file, "1,0.0,1.0,2.0,0.1,0.2,10.0,true")?;
        writeln!(file, "2,2.0,3.0,4.0,0.3,0.4,20.0,false")?;
        Ok(())
    }

    #[test]
    fn visualizer_writes_scatter_csv_regression() -> Result<(), Box<dyn Error>> {
        let temp = tempdir()?;
        let snapshots_dir = temp.path().join("snapshots_0001");
        create_dir_all(&snapshots_dir)?;

        let snapshot_path = snapshots_dir.join("snapshots.csv");
        create_sample_snapshot_file(&snapshot_path)?;

        process_run(temp.path())?;

        let scatter_path = snapshots_dir.join("scatter.csv");
        assert!(scatter_path.exists());

        let mut reader = csv::Reader::from_path(&scatter_path)?;
        let headers: Vec<String> = reader.headers()?.iter().map(str::to_string).collect();
        assert_eq!(headers, ["x", "y", "state0", "state1", "alive"]);

        let rows: Vec<Vec<String>> = reader
            .records()
            .map(|record| record.unwrap().iter().map(str::to_string).collect())
            .collect();

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ["0", "1", "0.1", "0.2", "true"]);
        assert_eq!(rows[1], ["2", "3", "0.3", "0.4", "false"]);
        Ok(())
    }
}
