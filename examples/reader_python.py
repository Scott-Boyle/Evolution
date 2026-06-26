"""Example Python reader for run exports (Parquet + manifest)
Requires: pyarrow, pandas
pip install pyarrow pandas
"""
import json
from pathlib import Path
import pyarrow.parquet as pq
import pandas as pd

RUN_DIR = Path('runs') / 'example_run'

def load_manifest(run_dir):
    with open(run_dir / 'manifest.json','r') as f:
        return json.load(f)

def read_snapshots(run_dir, limit=None):
    path = run_dir / 'snapshots.parquet'
    table = pq.read_table(path)
    df = table.to_pandas()
    if limit:
        return df.head(limit)
    return df

def main():
    manifest = load_manifest(RUN_DIR)
    print('Manifest:', manifest)
    df = read_snapshots(RUN_DIR, limit=10)
    print(df)
    # export a small CSV for quick visualization in another tool
    (RUN_DIR / 'snapshots_preview.csv').parent.mkdir(parents=True, exist_ok=True)
    df.to_csv(RUN_DIR / 'snapshots_preview.csv', index=False)
    print('Wrote snapshots_preview.csv')

if __name__ == '__main__':
    main()
