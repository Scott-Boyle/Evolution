// Minimal Rust example showing how to open a Parquet file using the `parquet` crate.
// Add to Cargo.toml:
// parquet = "8.0"  // or compatible version

use std::fs::File;
use std::path::Path;
use parquet::file::reader::{FileReader, SerializedFileReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("runs/example_run/snapshots.parquet");
    let file = File::open(path)?;
    let reader = SerializedFileReader::new(file)?;
    let iter = reader.get_row_iter(None)?;
    for (i, record) in iter.enumerate() {
        if i >= 10 { break; }
        println!("Record {}: {:?}", i, record);
    }
    Ok(())
}
