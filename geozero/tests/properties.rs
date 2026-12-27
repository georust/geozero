use geozero::error::Result;
use geozero::{ColumnValue, FeatureProcessor, GeomProcessor, Multiplexer, PropertyProcessor};

struct RecordUntil<'a>(&'a mut Vec<usize>, usize);

impl GeomProcessor for RecordUntil<'_> {}
impl FeatureProcessor for RecordUntil<'_> {}
impl PropertyProcessor for RecordUntil<'_> {
    fn property(&mut self, idx: usize, _: &str, _: &ColumnValue) -> Result<bool> {
        self.0.push(idx);
        Ok(idx == self.1)
    }
}

#[cfg(feature = "with-geojson")]
#[test]
fn geojson_skips_nulls_and_stops_on_request() -> Result<()> {
    use geozero::geojson::GeoJson;
    use geozero::{GeozeroDatasource, ProcessToJson};

    let mut input = GeoJson(
        r#"{
            "type": "Feature",
            "properties": {"a": null, "b": 1, "c": null, "d": true},
            "geometry": null
        }"#,
    );
    let json: serde_json::Value = serde_json::from_str(&input.to_json()?).unwrap();
    assert_eq!(
        json["features"][0]["properties"],
        serde_json::json!({"b": 1, "d": true})
    );

    let mut indices = Vec::new();
    input.process(&mut RecordUntil(&mut indices, 0))?;
    assert_eq!(indices, [0]);
    Ok(())
}

#[cfg(feature = "with-mvt")]
#[test]
fn mvt_skips_nulls_and_stops_on_request() -> Result<()> {
    use geozero::GeozeroDatasource;
    use geozero::mvt::{DEFAULT_EXTENT, MvtFeature, MvtGeometry, MvtLayer, MvtValue};

    let mut layer = MvtLayer::new("points", DEFAULT_EXTENT);
    layer.add_feature(MvtFeature {
        id: None,
        geometry: MvtGeometry::Point(geo_types::Point::new(1, 2)),
        properties: vec![
            ("a".into(), MvtValue::Null),
            ("b".into(), MvtValue::Int(1)),
            ("c".into(), MvtValue::Bool(true)),
        ],
    });
    let mut indices = Vec::new();
    layer.process(&mut RecordUntil(&mut indices, 0))?;
    assert_eq!(indices, [0]);
    Ok(())
}

#[cfg(feature = "with-csv")]
#[test]
fn csv_stops_properties_per_feature() -> Result<()> {
    use geozero::GeozeroDatasource;
    use geozero::csv::Csv;

    let mut input = Csv::new("geom", "a,geom,b\n1,POINT (1 2),2\n3,POINT (3 4),4");
    let mut indices = Vec::new();
    input.process(&mut RecordUntil(&mut indices, 0))?;
    assert_eq!(indices, [0, 0]);
    Ok(())
}

#[cfg(feature = "with-geo")]
#[test]
fn geo_feature_writer_requests_all_properties() -> Result<()> {
    use geozero::geo_types::GeoFeatureWriter;

    let mut writer = GeoFeatureWriter::default();
    writer.feature_begin(0)?;
    writer.properties_begin()?;
    assert!(!writer.property(0, "a", &ColumnValue::Int(1))?);
    Ok(())
}

#[test]
fn multiplex_stops_each_processor_independently() -> Result<()> {
    let mut first = Vec::new();
    let mut second = Vec::new();
    let mut processor = Multiplexer::new(RecordUntil(&mut first, 1), RecordUntil(&mut second, 0));
    for _ in 0..2 {
        processor.properties_begin()?;
        assert!(!processor.property(0, "a", &ColumnValue::Int(1))?);
        assert!(processor.property(1, "b", &ColumnValue::Int(2))?);
        processor.properties_end()?;
    }
    assert_eq!(first, [0, 1, 0, 1]);
    assert_eq!(second, [0, 0]);
    Ok(())
}
