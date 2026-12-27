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

/// Country geometry converted from longitude/latitude to unit-sphere vectors.
pub struct GlobeModel {
    pub countries: Vec<Country>,
    pub render_countries: Vec<RenderCountry>,
    pub grid: Vec<Vec<Vec3>>,
}

pub struct RenderCountry {
    pub triangles: Vec<[Vec3; 3]>,
    pub rings: Vec<Vec<Vec3>>,
}

impl GlobeModel {
    pub fn new(countries: Vec<Country>) -> Self {
        let render_countries = countries
            .iter()
            .map(|country| RenderCountry {
                triangles: country
                    .polygons
                    .iter()
                    .flat_map(|polygon| {
                        polygon
                            .triangles
                            .iter()
                            .map(|triangle| triangle.map(lat_lon_to_vec3))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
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
        }
    }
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
            radius: width.min(height) * 0.42 * view.zoom,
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

/// Clips a view-space triangle against the visible hemisphere.
pub fn clip_triangle_to_front(triangle: [Vec3; 3]) -> Vec<Vec3> {
    let mut result = Vec::with_capacity(4);
    for index in 0..triangle.len() {
        let current = triangle[index];
        let next = triangle[(index + 1) % triangle.len()];
        let current_inside = current.z >= 0.0;
        let next_inside = next.z >= 0.0;
        if current_inside {
            result.push(current);
        }
        if current_inside != next_inside {
            result.push(horizon_intersection(current, next));
        }
    }
    result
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
