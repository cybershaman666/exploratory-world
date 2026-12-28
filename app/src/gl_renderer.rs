use std::ffi::{c_void, CString};

use glam::Vec3;
use glow::HasContext;

use crate::globe::{clip_segment_to_front, lat_lon_to_vec3, GlobeModel, GlobeView, Projector};

const EARTH_TEXTURE_BYTES: &[u8] = include_bytes!("../../resources/textures/earth.png");

const VERTEX_SHADER: &str = r#"#version 330 core
layout(location = 0) in vec2 position;
layout(location = 1) in vec4 color;
layout(location = 2) in vec2 uv;
layout(location = 3) in vec2 light;
uniform vec2 viewport;
out vec4 vertex_color;
out vec2 vertex_uv;
out vec2 vertex_light;

void main() {
    vec2 zero_to_one = position / viewport;
    vec2 clip = zero_to_one * 2.0 - 1.0;
    gl_Position = vec4(clip.x, -clip.y, 0.0, 1.0);
    vertex_color = color;
    vertex_uv = uv;
    vertex_light = light;
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 330 core
in vec4 vertex_color;
in vec2 vertex_uv;
in vec2 vertex_light;
uniform sampler2D earth_texture;
uniform int textured;
out vec4 fragment_color;

void main() {
    if (textured == 1) {
        vec3 base = texture(earth_texture, vertex_uv).rgb;
        float diffuse = clamp(vertex_light.x, 0.0, 1.0);
        float specular = vertex_light.y;
        vec3 color = base * (0.70 + 0.30 * diffuse) + vec3(specular);
        fragment_color = vec4(color, 1.0);
    } else {
        fragment_color = vertex_color;
    }
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
    uv: [f32; 2],
    light: [f32; 2],
}

impl Vertex {
    fn new(position: [f32; 2], color: [f32; 4]) -> Self {
        Self {
            position,
            color,
            uv: [0.0, 0.0],
            light: [1.0, 0.0],
        }
    }

    fn textured(position: [f32; 2], uv: [f32; 2], diffuse: f32, specular: f32) -> Self {
        Self {
            position,
            color: [1.0, 1.0, 1.0, 1.0],
            uv,
            light: [diffuse, specular],
        }
    }
}

type GetProcAddress = unsafe extern "C" fn(*const u8) -> *const c_void;
type GetCurrentContext = unsafe extern "C" fn() -> *mut c_void;

/// Keeps the native libraries alive while glow uses their function pointers.
struct GlLoader {
    _libraries: Vec<*mut c_void>,
    get_proc_address: GetProcAddress,
}

impl GlLoader {
    fn new() -> Result<Self, String> {
        unsafe {
            let mut libraries = Vec::new();
            let glx = open_library("libGL.so.1")?;
            libraries.push(glx);
            let glx_current: GetCurrentContext = load_symbol(glx, b"glXGetCurrentContext\0")?;
            if !glx_current().is_null() {
                let get_proc_address = load_symbol(glx, b"glXGetProcAddress\0")?;
                return Ok(Self {
                    _libraries: libraries,
                    get_proc_address,
                });
            }

            let egl = open_library("libEGL.so.1")?;
            libraries.push(egl);
            let egl_current: GetCurrentContext = load_symbol(egl, b"eglGetCurrentContext\0")?;
            if !egl_current().is_null() {
                let get_proc_address = load_symbol(egl, b"eglGetProcAddress\0")?;
                return Ok(Self {
                    _libraries: libraries,
                    get_proc_address,
                });
            }
            Err("neither GLX nor EGL has a current context".to_string())
        }
    }

    fn get_proc_address(&self, name: &str) -> *const c_void {
        let name = CString::new(name).expect("OpenGL function names cannot contain NUL");
        unsafe { (self.get_proc_address)(name.as_ptr().cast()) }
    }
}

unsafe fn open_library(name: &str) -> Result<*mut c_void, String> {
    let name = CString::new(name).map_err(|error| error.to_string())?;
    let library = libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
    if library.is_null() {
        Err(library_error())
    } else {
        Ok(library)
    }
}

unsafe fn load_symbol<T: Copy>(library: *mut c_void, name: &'static [u8]) -> Result<T, String> {
    let symbol = libc::dlsym(library, name.as_ptr().cast());
    if symbol.is_null() {
        Err(library_error())
    } else {
        Ok(std::mem::transmute_copy(&symbol))
    }
}

unsafe fn library_error() -> String {
    let error = libc::dlerror();
    if error.is_null() {
        "unknown dynamic loader error".to_string()
    } else {
        std::ffi::CStr::from_ptr(error)
            .to_string_lossy()
            .into_owned()
    }
}

pub struct GlRenderer {
    _loader: GlLoader,
    gl: glow::Context,
    program: glow::Program,
    vertex_array: glow::VertexArray,
    buffer: glow::Buffer,
    texture: glow::Texture,
    viewport_location: Option<glow::UniformLocation>,
    texture_location: Option<glow::UniformLocation>,
    textured_location: Option<glow::UniformLocation>,
}

impl GlRenderer {
    pub fn new() -> Result<Self, String> {
        let loader = GlLoader::new()?;
        let gl =
            unsafe { glow::Context::from_loader_function(|name| loader.get_proc_address(name)) };

        let vertex_shader = unsafe { compile_shader(&gl, glow::VERTEX_SHADER, VERTEX_SHADER) }?;
        let fragment_shader =
            unsafe { compile_shader(&gl, glow::FRAGMENT_SHADER, FRAGMENT_SHADER) }?;
        let program = unsafe { gl.create_program() }?;
        unsafe {
            gl.attach_shader(program, vertex_shader);
            gl.attach_shader(program, fragment_shader);
            gl.link_program(program);
            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);
            if !gl.get_program_link_status(program) {
                return Err(gl.get_program_info_log(program));
            }
        }

        let (vertex_array, buffer) = unsafe { (gl.create_vertex_array()?, gl.create_buffer()?) };
        unsafe {
            gl.bind_vertex_array(Some(vertex_array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            let stride = std::mem::size_of::<Vertex>() as i32;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, stride, 8);
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_f32(2, 2, glow::FLOAT, false, stride, 24);
            gl.enable_vertex_attrib_array(3);
            gl.vertex_attrib_pointer_f32(3, 2, glow::FLOAT, false, stride, 32);
        }
        let viewport_location = unsafe { gl.get_uniform_location(program, "viewport") };
        let texture_location = unsafe { gl.get_uniform_location(program, "earth_texture") };
        let textured_location = unsafe { gl.get_uniform_location(program, "textured") };
        let texture = unsafe {
            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );
            let rgba = image::load_from_memory(EARTH_TEXTURE_BYTES)
                .map_err(|error| format!("could not decode Earth texture: {error}"))?
                .to_rgba8();
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGB8 as i32,
                rgba.width() as i32,
                rgba.height() as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(rgba.as_raw().as_slice())),
            );
            gl.generate_mipmap(glow::TEXTURE_2D);
            texture
        };

        Ok(Self {
            _loader: loader,
            gl,
            program,
            vertex_array,
            buffer,
            texture,
            viewport_location,
            texture_location,
            textured_location,
        })
    }

    pub fn render(
        &self,
        model: &GlobeModel,
        view: GlobeView,
        width: f32,
        height: f32,
        selected: Option<usize>,
    ) {
        let projector = Projector::new(view, width, height);
        unsafe {
            self.gl.viewport(0, 0, width as i32, height as i32);
            self.gl.clear_color(0.025, 0.035, 0.055, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
            self.gl.use_program(Some(self.program));
            self.gl
                .uniform_2_f32(self.viewport_location.as_ref(), width, height);
            self.gl.bind_vertex_array(Some(self.vertex_array));
            self.gl.enable(glow::BLEND);
            self.gl
                .blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            self.gl.disable(glow::DEPTH_TEST);

            self.gl.uniform_1_i32(self.textured_location.as_ref(), 0);
            self.draw(glow::TRIANGLES, &atmosphere_vertices(&projector));
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            self.gl.uniform_1_i32(self.texture_location.as_ref(), 0);
            self.gl.uniform_1_i32(self.textured_location.as_ref(), 1);
            self.draw(glow::TRIANGLES, &sphere_vertices(&projector));
            self.gl.uniform_1_i32(self.textured_location.as_ref(), 0);
            self.gl.line_width(0.8);
            self.draw(glow::LINE_LOOP, &sphere_outline(&projector));
            self.gl.line_width(0.45);
            self.draw(glow::LINES, &grid_vertices(model, &projector));
            if view.zoom >= 1.5 {
                self.gl.line_width(0.55);
                self.draw(
                    glow::LINES,
                    &country_border_vertices(model, &projector, selected, false),
                );
            }
            self.gl.line_width(1.4);
            self.draw(
                glow::LINES,
                &country_border_vertices(model, &projector, selected, true),
            );
            self.draw(glow::TRIANGLES, &marker_vertices(model, &projector));
        }
    }

    fn draw(&self, mode: u32, vertices: &[Vertex]) {
        if vertices.is_empty() {
            return;
        }
        unsafe {
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            let bytes = std::slice::from_raw_parts(
                vertices.as_ptr().cast::<u8>(),
                std::mem::size_of_val(vertices),
            );
            self.gl
                .buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::DYNAMIC_DRAW);
            self.gl.draw_arrays(mode, 0, vertices.len() as i32);
        }
    }
}

unsafe fn compile_shader(
    gl: &glow::Context,
    shader_type: u32,
    source: &str,
) -> Result<glow::Shader, String> {
    let shader = gl.create_shader(shader_type)?;
    gl.shader_source(shader, source);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        let log = gl.get_shader_info_log(shader);
        gl.delete_shader(shader);
        return Err(log);
    }
    Ok(shader)
}

fn atmosphere_vertices(projector: &Projector) -> Vec<Vertex> {
    let center = projector.center();
    let radius = projector.radius();
    let segments = 128;
    let mut vertices = Vec::with_capacity(segments * 6);
    let inner_color = [0.12, 0.32, 0.48, 0.13];
    let outer_color = [0.04, 0.14, 0.28, 0.0];
    for segment in 0..segments {
        let angle_a = segment as f32 / segments as f32 * std::f32::consts::TAU;
        let angle_b = (segment + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let inner_a = disk_point(center, radius, 1.0, angle_a);
        let inner_b = disk_point(center, radius, 1.0, angle_b);
        let outer_a = disk_point(center, radius, 1.09, angle_a);
        let outer_b = disk_point(center, radius, 1.09, angle_b);
        for (position, color) in [
            (inner_a, inner_color),
            (outer_a, outer_color),
            (outer_b, outer_color),
            (inner_a, inner_color),
            (outer_b, outer_color),
            (inner_b, inner_color),
        ] {
            vertices.push(Vertex::new(position, color));
        }
    }
    vertices
}

fn sphere_vertices(projector: &Projector) -> Vec<Vertex> {
    let center = projector.center();
    let radius = projector.radius();
    let rings = 48;
    let segments = 128;
    let mut vertices = Vec::with_capacity(rings * segments * 6);
    for ring in 0..rings {
        let inner = ring as f32 / rings as f32;
        let outer = (ring + 1) as f32 / rings as f32;
        for segment in 0..segments {
            let angle_a = segment as f32 / segments as f32 * std::f32::consts::TAU;
            let angle_b = (segment + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let inner_a = disk_point(center, radius, inner, angle_a);
            let inner_b = disk_point(center, radius, inner, angle_b);
            let outer_a = disk_point(center, radius, outer, angle_a);
            let outer_b = disk_point(center, radius, outer, angle_b);
            for position in [inner_a, outer_a, outer_b, inner_a, outer_b, inner_b] {
                vertices.push(textured_disk_vertex(projector, position));
            }
        }
    }
    vertices
}

fn disk_point(center: [f32; 2], radius: f32, distance: f32, angle: f32) -> [f32; 2] {
    [
        center[0] + radius * distance * angle.cos(),
        center[1] + radius * distance * angle.sin(),
    ]
}

fn textured_disk_vertex(projector: &Projector, position: [f32; 2]) -> Vertex {
    let center = projector.center();
    let radius = projector.radius();
    let x = (position[0] - center[0]) / radius;
    let y = (position[1] - center[1]) / radius;
    let z = (1.0 - (x * x + y * y).min(1.0)).sqrt();
    let view_point = Vec3::new(x, -y, z).normalize();
    let object_point = projector.object_point(view_point);
    let longitude = object_point.x.atan2(object_point.z);
    let latitude = object_point.y.clamp(-1.0, 1.0).asin();
    let uv = [
        longitude / std::f32::consts::TAU + 0.5,
        0.5 - latitude / std::f32::consts::PI,
    ];
    let light_direction = Vec3::new(-0.45, 0.35, 0.82).normalize();
    let diffuse = view_point.dot(light_direction).clamp(0.0, 1.0);
    let specular = diffuse.powi(24) * 0.045;
    Vertex::textured(position, uv, diffuse, specular)
}

fn sphere_outline(projector: &Projector) -> Vec<Vertex> {
    let center = projector.center();
    let radius = projector.radius();
    (0..128)
        .map(|segment| {
            let angle = segment as f32 / 128.0 * std::f32::consts::TAU;
            Vertex::new(
                [
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ],
                [0.18, 0.36, 0.46, 0.28],
            )
        })
        .collect()
}

fn grid_vertices(model: &GlobeModel, projector: &Projector) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for line in &model.grid {
        append_clipped_lines(&mut vertices, line, projector, [0.32, 0.52, 0.58, 0.035]);
    }
    vertices
}

fn country_border_vertices(
    model: &GlobeModel,
    projector: &Projector,
    selected: Option<usize>,
    selected_only: bool,
) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for (index, country) in model.render_countries.iter().enumerate() {
        if selected_only != (selected == Some(index)) {
            continue;
        }
        let color = if selected == Some(index) {
            [0.95, 0.68, 0.30, 0.95]
        } else {
            [0.10, 0.16, 0.14, 0.20]
        };
        for ring in &country.rings {
            append_clipped_lines(&mut vertices, ring, projector, color);
        }
    }
    vertices
}

fn marker_vertices(model: &GlobeModel, projector: &Projector) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for marker in &model.markers {
        let view_point = projector.view_point(lat_lon_to_vec3([marker.longitude, marker.latitude]));
        if view_point.z <= 0.05 {
            continue;
        }
        let center = projector.project_view(view_point);
        for (radius, color) in [
            (12.0, [0.95, 0.68, 0.30, 0.22]),
            (7.0, [0.95, 0.68, 0.30, 0.98]),
        ] {
            for segment in 0..24 {
                let angle_a = segment as f32 / 24.0 * std::f32::consts::TAU;
                let angle_b = (segment + 1) as f32 / 24.0 * std::f32::consts::TAU;
                vertices.push(Vertex::new(center, color));
                for angle in [angle_a, angle_b] {
                    vertices.push(Vertex::new(
                        [
                            center[0] + radius * angle.cos(),
                            center[1] + radius * angle.sin(),
                        ],
                        color,
                    ));
                }
            }
        }
    }
    vertices
}

fn append_clipped_lines(
    vertices: &mut Vec<Vertex>,
    line: &[Vec3],
    projector: &Projector,
    color: [f32; 4],
) {
    for pair in line.windows(2) {
        let start = projector.view_point(pair[0]);
        let end = projector.view_point(pair[1]);
        let Some((start, end)) = clip_segment_to_front(start, end) else {
            continue;
        };
        vertices.push(Vertex::new(projector.project_view(start), color));
        vertices.push(Vertex::new(projector.project_view(end), color));
    }
}
