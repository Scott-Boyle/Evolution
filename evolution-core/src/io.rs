use crate::types::{Agent, Aggregate, Event};
use serde_json::{json, Value};
use std::fs::{create_dir_all, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;

pub fn write_manifest(
    run_dir: &Path,
    run_id: &str,
    seed: u64,
    metadata: Option<Value>,
) -> std::io::Result<()> {
    create_dir_all(run_dir)?;
    let mut manifest = json!({"run_id": run_id, "seed": seed});
    if let Some(extra) = metadata {
        if let Some(map) = manifest.as_object_mut() {
            if let Some(extra_map) = extra.as_object() {
                for (key, value) in extra_map {
                    map.insert(key.clone(), value.clone());
                }
            } else {
                map.insert("metadata".to_string(), extra);
            }
        }
    }
    let mut f = File::create(run_dir.join("manifest.json"))?;
    f.write_all(manifest.to_string().as_bytes())?;
    Ok(())
}

pub fn export_snapshots_csv(run_dir: &Path, agents: &[Agent]) -> std::io::Result<()> {
    create_dir_all(run_dir)?;
    let mut f = File::create(run_dir.join("snapshots.csv"))?;
    writeln!(f, "id,x,y,z,state0,state1,energy,alive")?;
    for a in agents {
        let state = a.state.encode();
        writeln!(
            f,
            "{},{},{},{},{},{},{},{}",
            a.id, a.position.x, a.position.y, a.position.z, state[0], state[1], a.energy, a.alive
        )?;
    }
    Ok(())
}

pub fn export_events_parquet(run_dir: &Path, events: &[Event]) -> io::Result<()> {
    use parquet::column::writer::ColumnWriter;
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::{FileWriter, SerializedFileWriter};
    use parquet::schema::parser::parse_message_type;

    create_dir_all(run_dir)?;
    let file = File::create(run_dir.join("events.parquet"))?;

    let message_type = "\nmessage schema {\n  REQUIRED INT32 timestep;\n  REQUIRED BYTE_ARRAY event_type (UTF8);\n  REQUIRED INT64 entity_id;\n  OPTIONAL INT64 target_id;\n  REQUIRED BYTE_ARRAY details (UTF8);\n}\n";
    let schema = Arc::new(
        parse_message_type(message_type).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?,
    );
    let props = Arc::new(WriterProperties::builder().build());
    let mut writer = SerializedFileWriter::new(file, schema.clone(), props)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let mut row_group_writer = writer.next_row_group()?;

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int32ColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<i32> = events.iter().map(|e| e.timestep as i32).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::ByteArrayColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<parquet::data_type::ByteArray> = events
                .iter()
                .map(|e| parquet::data_type::ByteArray::from(e.event_type.as_str()))
                .collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int64ColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<i64> = events.iter().map(|e| e.entity_id as i64).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int64ColumnWriter(ref mut typed) = col_writer {
            let values: Vec<i64> = events
                .iter()
                .filter_map(|e| e.target_id.map(|id| id as i64))
                .collect();
            let def_levels: Vec<i16> = events
                .iter()
                .map(|e| if e.target_id.is_some() { 1 } else { 0 })
                .collect();
            let rep_levels: Vec<i16> = vec![0; def_levels.len()];
            typed
                .write_batch(&values, Some(&def_levels), Some(&rep_levels))
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::ByteArrayColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<parquet::data_type::ByteArray> = events
                .iter()
                .map(|e| parquet::data_type::ByteArray::from(e.details.as_str()))
                .collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    writer
        .close_row_group(row_group_writer)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    writer
        .close()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    Ok(())
}

pub fn export_aggregates_parquet(run_dir: &Path, aggregates: &[Aggregate]) -> io::Result<()> {
    use parquet::column::writer::ColumnWriter;
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::{FileWriter, SerializedFileWriter};
    use parquet::schema::parser::parse_message_type;

    create_dir_all(run_dir)?;
    let file = File::create(run_dir.join("aggregates.parquet"))?;

    let message_type = "\nmessage schema {\n  REQUIRED INT32 timestep;\n  REQUIRED INT32 population;\n  REQUIRED DOUBLE avg_energy;\n  REQUIRED DOUBLE avg_coherence;\n  REQUIRED DOUBLE diversity_metric;\n}\n";
    let schema = Arc::new(
        parse_message_type(message_type).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?,
    );
    let props = Arc::new(WriterProperties::builder().build());
    let mut writer = SerializedFileWriter::new(file, schema.clone(), props)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let mut row_group_writer = writer.next_row_group()?;

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int32ColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<i32> = aggregates.iter().map(|agg| agg.timestep as i32).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int32ColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<i32> = aggregates.iter().map(|agg| agg.population as i32).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    for values in [
        aggregates
            .iter()
            .map(|agg| agg.avg_energy)
            .collect::<Vec<f64>>(),
        aggregates
            .iter()
            .map(|agg| agg.avg_coherence)
            .collect::<Vec<f64>>(),
        aggregates
            .iter()
            .map(|agg| agg.diversity_metric)
            .collect::<Vec<f64>>(),
    ] {
        if let Some(mut col_writer) = row_group_writer
            .next_column()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
        {
            if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
                typed
                    .write_batch(&values, None, None)
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            }
            row_group_writer
                .close_column(col_writer)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
    }

    writer
        .close_row_group(row_group_writer)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    writer
        .close()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    Ok(())
}

pub fn export_snapshots_parquet(run_dir: &Path, agents: &[Agent]) -> io::Result<()> {
    use parquet::column::writer::ColumnWriter;
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::{FileWriter, SerializedFileWriter};
    use parquet::schema::parser::parse_message_type;

    create_dir_all(run_dir)?;
    let file = File::create(run_dir.join("snapshots.parquet"))?;

    let message_type = "\nmessage schema {\n  REQUIRED INT64 id;\n  REQUIRED DOUBLE x;\n  REQUIRED DOUBLE y;\n  REQUIRED DOUBLE z;\n  REQUIRED DOUBLE state0;\n  REQUIRED DOUBLE state1;\n  REQUIRED DOUBLE energy;\n  REQUIRED BOOLEAN alive;\n}\n";
    let schema = Arc::new(
        parse_message_type(message_type).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?,
    );
    let props = Arc::new(WriterProperties::builder().build());
    let mut writer = SerializedFileWriter::new(file, schema.clone(), props)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let mut row_group_writer = writer.next_row_group()?;
    // id column
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::Int64ColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<i64> = agents.iter().map(|a| a.id as i64).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // x
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.position.x).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // y
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.position.y).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // z
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.position.z).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // state0
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.state.encode()[0]).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // state1
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.state.encode()[1]).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // energy
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::DoubleColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<f64> = agents.iter().map(|a| a.energy).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }
    // alive
    if let Some(mut col_writer) = row_group_writer
        .next_column()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
    {
        if let ColumnWriter::BoolColumnWriter(ref mut typed) = col_writer {
            let vals: Vec<bool> = agents.iter().map(|a| a.alive).collect();
            typed
                .write_batch(&vals, None, None)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        }
        row_group_writer
            .close_column(col_writer)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    }

    writer
        .close_row_group(row_group_writer)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    writer
        .close()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use parquet::file::reader::{FileReader, SerializedFileReader};
    use parquet::record::RowAccessor;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn parquet_writer_roundtrips_snapshots() -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempdir()?;
        let agents = vec![Agent::new(1, 0.5, -0.7, 0.25), Agent::new(2, 1.0, 2.0, 3.0)];
        export_snapshots_parquet(temp.path(), &agents)?;

        let file = File::open(temp.path().join("snapshots.parquet"))?;
        let reader = SerializedFileReader::new(file)?;
        let mut row_iter = reader.get_row_iter(None)?;
        let row0 = row_iter.next().ok_or("missing first row")?;
        assert_eq!(row0.get_long(0)?, 1);
        assert_eq!(row0.get_double(4)?, 1.0);
        assert_eq!(row0.get_double(5)?, 0.0);
        assert!(row0.get_bool(7)?);

        let row1 = row_iter.next().ok_or("missing second row")?;
        assert_eq!(row1.get_long(0)?, 2);
        assert_eq!(row1.get_double(4)?, 1.0);
        assert_eq!(row1.get_double(5)?, 0.0);
        assert!(row1.get_bool(7)?);
        Ok(())
    }

    #[test]
    fn csv_writer_includes_state_columns() -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempdir()?;
        let agents = vec![Agent::new(1, 0.0, 0.0, 0.0)];
        export_snapshots_csv(temp.path(), &agents)?;

        let contents = std::fs::read_to_string(temp.path().join("snapshots.csv"))?;
        assert!(contents.contains("state0,state1"));
        assert!(
            contents.contains("1,0,0,0,1,0,1,true")
                || contents.contains("1,0.0,0.0,0.0,1.0,0.0,1.0,true")
        );
        Ok(())
    }

    #[test]
    fn parquet_writer_roundtrips_events_and_aggregates() -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempdir()?;

        let events = vec![
            Event::birth(1, 10, 5),
            Event::death(2, 5, "energy_or_coherence"),
        ];
        export_events_parquet(temp.path(), &events)?;

        let aggregates = vec![
            Aggregate::new(1, 2, 0.9, 0.8, 0.15),
            Aggregate::new(2, 1, 0.5, 0.6, 0.2),
        ];
        export_aggregates_parquet(temp.path(), &aggregates)?;

        let event_file = File::open(temp.path().join("events.parquet"))?;
        let event_reader = SerializedFileReader::new(event_file)?;
        let mut event_rows = event_reader.get_row_iter(None)?;
        let event0 = event_rows.next().ok_or("missing first event row")?;
        assert_eq!(event0.get_int(0)?, 1);
        assert_eq!(event0.get_string(1)?, "birth");
        assert_eq!(event0.get_long(2)?, 10);
        assert_eq!(event0.get_string(4)?, "replication");

        let event1 = event_rows.next().ok_or("missing second event row")?;
        assert_eq!(event1.get_int(0)?, 2);
        assert_eq!(event1.get_string(1)?, "death");
        assert_eq!(event1.get_long(2)?, 5);
        assert_eq!(event1.get_string(4)?, "energy_or_coherence");

        let agg_file = File::open(temp.path().join("aggregates.parquet"))?;
        let agg_reader = SerializedFileReader::new(agg_file)?;
        let mut agg_rows = agg_reader.get_row_iter(None)?;
        let agg0 = agg_rows.next().ok_or("missing first aggregate row")?;
        assert_eq!(agg0.get_int(0)?, 1);
        assert_eq!(agg0.get_double(2)?, 0.9);
        let agg1 = agg_rows.next().ok_or("missing second aggregate row")?;
        assert_eq!(agg1.get_int(0)?, 2);
        assert_eq!(agg1.get_double(4)?, 0.2);

        Ok(())
    }
}
