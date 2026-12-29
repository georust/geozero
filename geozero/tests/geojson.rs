use geozero::ToJson;
use geozero::wkt::Wkt;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[test]
fn wkt_to_geojson_feature() -> Result<()> {
    let wkt = Wkt("MULTIPOLYGON (((40 40, 20 45, 45 30, 40 40)),
                         ((35 10, 45 45, 15 40, 10 20, 35 10),
                         (20 30, 35 35, 30 20, 20 30)))");
    let json = wkt.to_json()?;

    println!("{json}");
    assert_eq!(
        &json,
        r#"{"type": "MultiPolygon", "coordinates": [[[[40,40],[20,45],[45,30],[40,40]]],[[[35,10],[45,45],[15,40],[10,20],[35,10]],[[20,30],[35,35],[30,20],[20,30]]]]}"#
    );
    Ok(())
}

#[test]
fn feature_collection_round_trip() -> Result<()> {
    use geozero::GeozeroDatasource;
    use geozero::geojson::{GeoJson, GeoJsonLineWriter, GeoJsonWriter, read_geojson_fc};

    let input = r#"{"type":"FeatureCollection","features":[
        {"type":"Feature","properties":{},"geometry":{"type":"Point","coordinates":[1,2]}},
        {"type":"Feature","properties":{},"geometry":{"type":"Point","coordinates":[3,4]}}
    ]}"#;
    let mut output = Vec::new();
    GeoJson(input).process(&mut GeoJsonWriter::new(&mut output))?;
    let actual: serde_json::Value = serde_json::from_slice(&output)?;
    assert_eq!(actual, serde_json::from_str::<serde_json::Value>(input)?);

    output.clear();
    read_geojson_fc(input.as_bytes(), &mut GeoJsonLineWriter::new(&mut output))?;
    let features = std::str::from_utf8(&output)?
        .lines()
        .map(serde_json::from_str::<serde_json::Value>)
        .collect::<serde_json::Result<Vec<_>>>()?;
    assert_eq!(features, *actual["features"].as_array().unwrap());
    Ok(())
}
