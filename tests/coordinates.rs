use std::process::Command;

#[test]
fn append_coordinates_to_tag_changes() {
    let output = Command::new(env!("CARGO_BIN_EXE_osm-tag-csv-history"))
        .args([
            "-i",
            "example.osh.pbf",
            "-o",
            "-",
            "-C",
            "id,new_version,old_lat,old_lng",
            "--append-columns",
            "new_lat,new_lng",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let csv = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<_> = csv.lines().collect();
    assert_eq!(rows[0], "id,new_version,old_lat,old_lng,new_lat,new_lng");
    assert!(rows.contains(&"n1,1,,,0,0"));
    assert!(rows.contains(&"n1,2,0,0,0,0"));
    assert!(rows.contains(&"n3,2,0,0,,"));
    // Node 2 moved in version 4 without a tag change.
    assert!(!rows.iter().any(|row| row.starts_with("n2,4,")));
}
