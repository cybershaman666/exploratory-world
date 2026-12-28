use std::f32::consts::{PI, TAU};

use ew_core::Country;
use glam::{Mat3, Vec3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobeView {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}

impl Default for GlobeView {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
        }
    }
}

impl GlobeView {
    pub fn interpolate(self, target: Self, factor: f32) -> Self {
        let factor = factor.clamp(0.0, 1.0);
        Self {
            yaw: self.yaw + angle_delta(self.yaw, target.yaw) * factor,
            pitch: self.pitch + (target.pitch - self.pitch) * factor,
            zoom: if self.zoom > 0.0 && target.zoom > 0.0 {
                (self.zoom.ln() + (target.zoom.ln() - self.zoom.ln()) * factor).exp()
            } else {
                self.zoom + (target.zoom - self.zoom) * factor
            },
        }
    }

    pub fn is_close_to(self, target: Self) -> bool {
        angle_delta(self.yaw, target.yaw).abs() < 0.001
            && (self.pitch - target.pitch).abs() < 0.001
            && (self.zoom - target.zoom).abs() < 0.001
    }
}

/// Creates a view which puts the supplied location in the center of the globe.
pub fn view_for_location(lon: f64, lat: f64, zoom: f32) -> GlobeView {
    GlobeView {
        yaw: normalize_angle(-(lon.to_radians() as f32)),
        pitch: lat.clamp(-85.0, 85.0).to_radians() as f32,
        zoom,
    }
}

fn normalize_angle(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn angle_delta(from: f32, to: f32) -> f32 {
    normalize_angle(to - from)
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobeMarker {
    pub entity_id: String,
    pub title: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// Country geometry converted from longitude/latitude to unit-sphere vectors.
pub struct GlobeModel {
    pub countries: Vec<Country>,
    pub render_countries: Vec<RenderCountry>,
    pub grid: Vec<Vec<Vec3>>,
    pub markers: Vec<GlobeMarker>,
}

pub struct RenderCountry {
    pub rings: Vec<Vec<Vec3>>,
}

impl GlobeModel {
    pub fn new(countries: Vec<Country>) -> Self {
        let render_countries = countries
            .iter()
            .map(|country| RenderCountry {
                rings: country
                    .polygons
                    .iter()
                    .flat_map(|polygon| {
                        polygon
                            .rings
                            .iter()
                            .map(|ring| ring.iter().map(|point| lat_lon_to_vec3(*point)).collect())
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            })
            .collect();

        Self {
            countries,
            render_countries,
            grid: make_grid(),
            markers: Vec::new(),
        }
    }

    pub fn country_center(&self, index: usize) -> Option<(f64, f64)> {
        let ring = self
            .render_countries
            .get(index)?
            .rings
            .iter()
            .max_by_key(|ring| ring.len())?;
        if ring.is_empty() {
            return None;
        }
        let mut center = Vec3::ZERO;
        for point in ring {
            center += *point;
        }
        if center.length_squared() < f32::EPSILON {
            return ring.first().map(|point| vec3_to_lat_lon(*point));
        }
        Some(vec3_to_lat_lon((center / ring.len() as f32).normalize()))
    }
}

/// Converts logarithmic zoom into a radius with finer control near the surface.
pub fn zoom_to_radius(zoom: f32) -> f32 {
    zoom.max(0.05).powf(0.62)
}

/// Orthographic projection of the unit sphere into GTK pixel coordinates.
pub struct Projector {
    rotation: Mat3,
    center: [f32; 2],
    radius: f32,
}

impl Projector {
    pub fn new(view: GlobeView, width: f32, height: f32) -> Self {
        let width = width.max(1.0);
        let height = height.max(1.0);
        Self {
            rotation: Mat3::from_rotation_x(view.pitch) * Mat3::from_rotation_y(view.yaw),
            center: [width * 0.5, height * 0.5],
            radius: width.min(height) * 0.42 * zoom_to_radius(view.zoom),
        }
    }

    pub fn center(&self) -> [f32; 2] {
        self.center
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn view_point(&self, point: Vec3) -> Vec3 {
        self.rotation * point
    }

    pub fn object_point(&self, view_point: Vec3) -> Vec3 {
        self.rotation.transpose() * view_point
    }

    /// Projects an already rotated point. The y axis points down in GTK.
    pub fn project_view(&self, point: Vec3) -> [f32; 2] {
        [
            self.center[0] + point.x * self.radius,
            self.center[1] - point.y * self.radius,
        ]
    }

    /// Converts a visible screen point back to longitude/latitude.
    pub fn unproject(&self, x: f32, y: f32) -> Option<(f64, f64)> {
        if self.radius <= 0.0 {
            return None;
        }
        let view_x = (x - self.center[0]) / self.radius;
        let view_y = (self.center[1] - y) / self.radius;
        let radius_squared = view_x * view_x + view_y * view_y;
        if radius_squared > 1.0 {
            return None;
        }
        let view_point = Vec3::new(view_x, view_y, (1.0 - radius_squared).sqrt());
        let point = self.rotation.transpose() * view_point;
        Some(vec3_to_lat_lon(point))
    }
}

/// Keeps only the part of a segment on the camera-facing hemisphere.
pub fn clip_segment_to_front(start: Vec3, end: Vec3) -> Option<(Vec3, Vec3)> {
    let start_inside = start.z >= 0.0;
    let end_inside = end.z >= 0.0;
    match (start_inside, end_inside) {
        (true, true) => Some((start, end)),
        (false, false) => None,
        (true, false) => Some((start, horizon_intersection(start, end))),
        (false, true) => Some((horizon_intersection(start, end), end)),
    }
}

pub fn lat_lon_to_vec3(point: [f64; 2]) -> Vec3 {
    let lon = point[0].to_radians() as f32;
    let lat = point[1].to_radians() as f32;
    Vec3::new(lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos())
}

pub fn vec3_to_lat_lon(point: Vec3) -> (f64, f64) {
    let lon = point.x.atan2(point.z).to_degrees() as f64;
    let lat = point.y.clamp(-1.0, 1.0).asin().to_degrees() as f64;
    (lon, lat)
}

fn horizon_intersection(start: Vec3, end: Vec3) -> Vec3 {
    let denominator = start.z - end.z;
    if denominator.abs() < f32::EPSILON {
        return start;
    }
    let factor = start.z / denominator;
    start + (end - start) * factor
}

fn make_grid() -> Vec<Vec<Vec3>> {
    let mut grid = Vec::new();
    for lon in (-180..180).step_by(30) {
        let mut line = Vec::new();
        for lat in (-90..=90).step_by(3) {
            line.push(lat_lon_to_vec3([lon as f64, lat as f64]));
        }
        grid.push(line);
    }
    for lat in (-60..=60).step_by(30) {
        let mut line = Vec::new();
        for lon in (-180..=180).step_by(3) {
            line.push(lat_lon_to_vec3([lon as f64, lat as f64]));
        }
        grid.push(line);
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_projection_round_trips_through_the_sphere() {
        let view = GlobeView {
            yaw: 0.4,
            pitch: -0.2,
            zoom: 1.3,
        };
        let projector = Projector::new(view, 800.0, 600.0);
        let point = lat_lon_to_vec3([15.0, 50.0]);
        let view_point = projector.view_point(point);
        if view_point.z <= 0.0 {
            return;
        }
        let screen = projector.project_view(view_point);
        let (lon, lat) = projector.unproject(screen[0], screen[1]).unwrap();
        assert!((lon - 15.0).abs() < 0.001);
        assert!((lat - 50.0).abs() < 0.001);
    }

    #[test]
    fn focused_location_is_centered() {
        let lon = 15.0;
        let lat = 50.0;
        let view = view_for_location(lon, lat, 1.0);
        let projector = Projector::new(view, 800.0, 600.0);
        let view_point = projector.view_point(lat_lon_to_vec3([lon, lat]));
        assert!(view_point.x.abs() < 0.001);
        assert!(view_point.y.abs() < 0.001);
        assert!((view_point.z - 1.0).abs() < 0.001);
    }

    #[test]
    fn view_interpolation_moves_toward_the_target() {
        let start = GlobeView::default();
        let target = GlobeView {
            yaw: 1.0,
            pitch: 0.5,
            zoom: 2.0,
        };
        let next = start.interpolate(target, 0.25);
        assert!(next.yaw > start.yaw && next.yaw < target.yaw);
        assert!(!next.is_close_to(target));
        assert!(next.interpolate(target, 1.0).is_close_to(target));
    }

    #[test]
    fn zoom_is_logarithmic_and_softens_near_the_surface() {
        let start = GlobeView::default();
        let target = GlobeView {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 16.0,
        };
        let halfway = start.interpolate(target, 0.5);
        assert!((halfway.zoom - 4.0).abs() < 0.001);
        assert!(zoom_to_radius(16.0) < 16.0);
        assert!(zoom_to_radius(4.0) > zoom_to_radius(1.0));
    }

    #[test]
    fn back_facing_segments_are_clipped() {
        let start = Vec3::new(0.0, 0.0, 1.0);
        let end = Vec3::new(0.0, 0.0, -1.0);
        let clipped = clip_segment_to_front(start, end).unwrap();
        assert!(clipped.0.z >= 0.0);
        assert!(clipped.1.z >= 0.0);
        let behind_start = Vec3::new(0.0, 0.0, -1.0);
        let behind_end = Vec3::new(1.0, 0.0, -1.0);
        assert!(clip_segment_to_front(behind_start, behind_end).is_none());
    }
}
