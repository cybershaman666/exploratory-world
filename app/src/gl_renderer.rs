use std::ffi::{c_void, CString};

use glam::Vec3;
use glow::HasContext;

use crate::globe::{
    clip_segment_to_front, clip_triangle_to_front, GlobeModel, GlobeView, Projector,
};

const VERTEX_SHADER: &str = r#"#version 330 core
layout(location = 0) in vec2 position;
layout(location = 1) in vec4 color;
uniform vec2 viewport;
out vec4 vertex_color;

void main() {
    vec2 zero_to_one = position / viewport;
    vec2 clip = zero_to_one * 2.0 - 1.0;
    gl_Position = vec4(clip.x, -clip.y, 0.0, 1.0);
    vertex_color = color;
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 330 core
in vec4 vertex_color;
out vec4 fragment_color;

void main() {
    fragment_color = vertex_color;
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

impl Vertex {
    fn new(position: [f32; 2], color: [f32; 4]) -> Self {
        Self { position, color }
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
    viewport_location: Option<glow::UniformLocation>,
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
        }
        let viewport_location = unsafe { gl.get_uniform_location(program, "viewport") };

        Ok(Self {
            _loader: loader,
            gl,
            program,
            vertex_array,
            buffer,
            viewport_location,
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

            self.draw(glow::TRIANGLES, &sphere_vertices(&projector));
            self.gl.line_width(1.0);
            self.draw(glow::LINE_LOOP, &sphere_outline(&projector));
            self.draw(glow::LINES, &grid_vertices(model, &projector));
            self.draw(
                glow::TRIANGLES,
                &country_fill_vertices(model, &projector, selected),
            );
            self.draw(
                glow::LINES,
                &country_border_vertices(model, &projector, selected, false),
            );
            self.gl.line_width(2.0);
            self.draw(
                glow::LINES,
                &country_border_vertices(model, &projector, selected, true),
            );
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

fn sphere_vertices(projector: &Projector) -> Vec<Vertex> {
    let center = projector.center();
    let radius = projector.radius();
    let segments = 128;
    let mut vertices = Vec::with_capacity(segments * 3);
    let center_color = [0.10, 0.24, 0.31, 1.0];
    for segment in 0..segments {
        let angle_a = segment as f32 / segments as f32 * std::f32::consts::TAU;
        let angle_b = (segment + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let point_a = [
            center[0] + radius * angle_a.cos(),
            center[1] + radius * angle_a.sin(),
        ];
        let point_b = [
            center[0] + radius * angle_b.cos(),
            center[1] + radius * angle_b.sin(),
        ];
        vertices.push(Vertex::new(center, center_color));
        vertices.push(Vertex::new(point_a, ocean_color(angle_a)));
        vertices.push(Vertex::new(point_b, ocean_color(angle_b)));
    }
    vertices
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
                [0.20, 0.42, 0.50, 0.45],
            )
        })
        .collect()
}

fn ocean_color(angle: f32) -> [f32; 4] {
    let light = 0.5 + 0.5 * (angle - 2.3).cos();
    [
        0.025 + 0.035 * light,
        0.075 + 0.085 * light,
        0.13 + 0.11 * light,
        1.0,
    ]
}

fn grid_vertices(model: &GlobeModel, projector: &Projector) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for line in &model.grid {
        append_clipped_lines(&mut vertices, line, projector, [0.32, 0.52, 0.58, 0.16]);
    }
    vertices
}

fn country_fill_vertices(
    model: &GlobeModel,
    projector: &Projector,
    selected: Option<usize>,
) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    for (index, country) in model.render_countries.iter().enumerate() {
        let color = if selected == Some(index) {
            [0.82, 0.57, 0.25, 1.0]
        } else if index % 3 == 0 {
            [0.40, 0.51, 0.34, 1.0]
        } else {
            [0.35, 0.47, 0.31, 1.0]
        };
        for triangle in &country.triangles {
            let view_triangle = triangle.map(|point| projector.view_point(point));
            let clipped = clip_triangle_to_front(view_triangle);
            if clipped.len() < 3 {
                continue;
            }
            for index in 1..clipped.len() - 1 {
                for point in [clipped[0], clipped[index], clipped[index + 1]] {
                    vertices.push(Vertex::new(projector.project_view(point), color));
                }
            }
        }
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
            [0.98, 0.72, 0.32, 1.0]
        } else {
            [0.12, 0.20, 0.17, 0.85]
        };
        for ring in &country.rings {
            append_clipped_lines(&mut vertices, ring, projector, color);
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
