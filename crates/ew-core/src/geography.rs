use std::str::FromStr;

use geo::{Coord, LineString, Polygon, TriangulateEarcut};
use geojson::{GeoJson, GeometryValue, PolygonType};

const COUNTRIES_GEOJSON: &str =
    include_str!("../../../data/seed/ne_110m_admin_0_countries.geojson");

/// A country with its geographic outlines and precomputed fill triangles.
#[derive(Debug, Clone, PartialEq)]
pub struct Country {
    pub id: String,
    pub name: String,
    pub iso_a3: String,
    pub geometry_json: String,
    pub polygons: Vec<CountryPolygon>,
}

/// A polygon in longitude/latitude coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct CountryPolygon {
    pub rings: Vec<Vec<[f64; 2]>>,
    pub triangles: Vec<[[f64; 2]; 3]>,
}

impl Country {
    /// Tests whether a longitude/latitude point lies inside this country.
    /// Shifted longitudes also cover features crossing the antimeridian.
    pub fn contains(&self, lon: f64, lat: f64) -> bool {
        [lon, lon - 360.0, lon + 360.0]
            .into_iter()
            .any(|candidate| {
                self.polygons.iter().any(|polygon| {
                    let Some(exterior) = polygon.rings.first() else {
                        return false;
                    };
                    ring_contains(exterior, candidate, lat)
                        && !polygon
                            .rings
                            .iter()
                            .skip(1)
                            .any(|hole| ring_contains(hole, candidate, lat))
                })
            })
    }
}

/// Loads the bundled Natural Earth 110m country dataset.
pub fn load_countries() -> Result<Vec<Country>, String> {
    parse_countries(COUNTRIES_GEOJSON)
}

/// Parses country polygons from a GeoJSON feature collection.
pub fn parse_countries(input: &str) -> Result<Vec<Country>, String> {
    let geojson = GeoJson::from_str(input).map_err(|error| error.to_string())?;
    let features = match geojson {
        GeoJson::FeatureCollection(collection) => collection.features,
        GeoJson::Feature(feature) => vec![feature],
        _ => return Err("expected a GeoJSON feature or feature collection".to_string()),
    };

    let mut countries = Vec::new();
    for (index, feature) in features.into_iter().enumerate() {
        let Some(geometry) = feature.geometry.as_ref() else {
            continue;
        };
        let polygons: Vec<&PolygonType> = match &geometry.value {
            GeometryValue::Polygon { coordinates } => vec![coordinates],
            GeometryValue::MultiPolygon { coordinates } => coordinates.iter().collect(),
            _ => continue,
        };
        if polygons.is_empty() {
            continue;
        }

        let name = feature
            .properties
            .as_ref()
            .and_then(|properties| properties.get("NAME"))
            .and_then(|value| value.as_str())
            .or_else(|| {
                feature
                    .properties
                    .as_ref()
                    .and_then(|properties| properties.get("ADMIN"))
                    .and_then(|value| value.as_str())
            })
            .map(str::to_string)
            .unwrap_or_else(|| format!("Unknown {}", index + 1));
        let iso_a3 = feature
            .properties
            .as_ref()
            .and_then(|properties| properties.get("ISO_A3"))
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_string();
        let adm0_a3 = feature
            .properties
            .as_ref()
            .and_then(|properties| properties.get("ADM0_A3"))
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_string();
        let id = if !adm0_a3.is_empty() && adm0_a3 != "-99" {
            adm0_a3
        } else if !iso_a3.is_empty() && iso_a3 != "-99" {
            iso_a3.clone()
        } else {
            name.clone()
        };

        countries.push(Country {
            id,
            name,
            iso_a3,
            geometry_json: geometry.to_string(),
            polygons: polygons.into_iter().map(polygon_from_geojson).collect(),
        });
    }

    Ok(countries)
}

/// Returns the first country containing the supplied point.
pub fn country_at(countries: &[Country], lon: f64, lat: f64) -> Option<usize> {
    countries
        .iter()
        .position(|country| country.contains(lon, lat))
}

fn polygon_from_geojson(polygon: &PolygonType) -> CountryPolygon {
    let rings: Vec<Vec<[f64; 2]>> = polygon
        .iter()
        .map(|ring| {
            ring.iter()
                .filter_map(|position| (position.len() >= 2).then_some([position[0], position[1]]))
                .collect()
        })
        .collect();
    let triangles = triangulate(&rings);
    CountryPolygon { rings, triangles }
}

fn triangulate(rings: &[Vec<[f64; 2]>]) -> Vec<[[f64; 2]; 3]> {
    let Some((exterior, holes)) = rings.split_first() else {
        return Vec::new();
    };
    if exterior.len() < 3 {
        return Vec::new();
    }

    let polygon = Polygon::new(
        line_string(exterior),
        holes.iter().map(|ring| line_string(ring)).collect(),
    );
    polygon
        .earcut_triangles()
        .into_iter()
        .map(|triangle| {
            let a = triangle.v1();
            let b = triangle.v2();
            let c = triangle.v3();
            [[a.x, a.y], [b.x, b.y], [c.x, c.y]]
        })
        .collect()
}

fn line_string(ring: &[[f64; 2]]) -> LineString<f64> {
    let mut points: Vec<Coord<f64>> = ring
        .iter()
        .map(|point| Coord {
            x: point[0],
            y: point[1],
        })
        .collect();
    if points.len() > 1 && points.first() != points.last() {
        points.push(points[0]);
    }
    LineString::new(points)
}

fn ring_contains(ring: &[[f64; 2]], lon: f64, lat: f64) -> bool {
    if ring.len() < 3 {
        return false;
    }

    let mut inside = false;
    let mut previous = ring.len() - 1;
    for current in 0..ring.len() {
        let [current_lon, current_lat] = ring[current];
        let [previous_lon, previous_lat] = ring[previous];
        let crosses_latitude = (current_lat > lat) != (previous_lat > lat);
        if crosses_latitude {
            let intersection_lon = (previous_lon - current_lon) * (lat - current_lat)
                / (previous_lat - current_lat)
                + current_lon;
            if lon < intersection_lon {
                inside = !inside;
            }
        }
        previous = current;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_dataset_is_available_offline() {
        let countries = load_countries().expect("bundled countries should parse");
        assert_eq!(countries.len(), 177);
        assert!(countries.iter().any(|country| country.name == "Czechia"));
        assert!(countries.iter().any(|country| country.id == "FRA"));
        assert!(countries.iter().all(|country| !country.polygons.is_empty()));
    }

    #[test]
    fn point_inside_polygon_is_found() {
        let input = r#"{
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "properties": {"NAME": "Testland", "ISO_A3": "TST"},
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0], [-10.0, -10.0]]]
                }
            }]
        }"#;
        let countries = parse_countries(input).expect("test polygon should parse");
        assert_eq!(countries[0].polygons[0].triangles.len(), 2);
        assert_eq!(country_at(&countries, 0.0, 0.0), Some(0));
        assert_eq!(country_at(&countries, 20.0, 20.0), None);
    }
}
