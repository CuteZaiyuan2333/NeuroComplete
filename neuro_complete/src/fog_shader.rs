use glow::HasContext;
use std::sync::Arc;

/// Manages fog effect shader lifecycle and rendering for Startup state
pub struct FogShaderManager {
    program: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    vbo: Option<glow::Buffer>,
}

impl FogShaderManager {
    pub fn new() -> Self {
        Self {
            program: None,
            vao: None,
            vbo: None,
        }
    }

    /// Initialize shader program and vertex data (call once in first render)
    pub fn initialize(&mut self, gl: &Arc<glow::Context>) -> Result<(), String> {
        if self.program.is_some() {
            return Ok(()); // Already initialized
        }

        unsafe {
            // Vertex shader: simple fullscreen triangle/quad
            let vertex_source = r#"
#version 330 core
const vec2 vertices[3] = vec2[3](
    vec2(-1.0, -1.0),
    vec2( 3.0, -1.0),
    vec2(-1.0,  3.0)
);
void main() {
    gl_Position = vec4(vertices[gl_VertexID], 0.0, 1.0);
}
"#;

            // Fragment shader: adapted from MainMenuShader.gsls
            let fragment_source = r#"
#version 330 core
uniform float iTime;
uniform vec2 iResolution;
uniform float uAlpha; // Fade-out multiplier

out vec4 fragColor;

// Perlin noise (Stefan Gustavson)
vec4 permute(vec4 x) { return mod(((x*34.0)+1.0)*x, 289.0); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }
vec2 fade(vec2 t) { return t*t*t*(t*(t*6.0-15.0)+10.0); }

float cnoise(vec2 P, float seed) {
    vec4 Pi = floor(P.xyxy) + vec4(0.0, 0.0, 1.0, 1.0);
    vec4 Pf = fract(P.xyxy) - vec4(0.0, 0.0, 1.0, 1.0);
    Pi = mod(Pi, 289.0);
    vec4 ix = Pi.xzxz;
    vec4 iy = Pi.yyww;
    vec4 fx = Pf.xzxz;
    vec4 fy = Pf.yyww;
    vec4 i = permute(permute(ix) + iy + seed);
    vec4 gx = 2.0 * fract(i * 0.0243902439) - 1.0;
    vec4 gy = abs(gx) - 0.5;
    vec4 tx = floor(gx + 0.5);
    gx = gx - tx;
    vec2 g00 = vec2(gx.x,gy.x);
    vec2 g10 = vec2(gx.y,gy.y);
    vec2 g01 = vec2(gx.z,gy.z);
    vec2 g11 = vec2(gx.w,gy.w);
    vec4 norm = taylorInvSqrt(vec4(dot(g00, g00), dot(g10, g10), dot(g01, g01), dot(g11, g11)));
    g00 *= norm.x;
    g10 *= norm.y;
    g01 *= norm.z;
    g11 *= norm.w;
    float n00 = dot(g00, vec2(fx.x, fy.x));
    float n10 = dot(g10, vec2(fx.y, fy.y));
    float n01 = dot(g01, vec2(fx.z, fy.z));
    float n11 = dot(g11, vec2(fx.w, fy.w));
    vec2 fade_xy = fade(Pf.xy);
    vec2 n_x = mix(vec2(n00, n01), vec2(n10, n11), fade_xy.x);
    float n_xy = mix(n_x.x, n_x.y, fade_xy.y);
    return 2.3 * n_xy;
}

// FBM for Perlin (smoother fog)
float fbm(vec2 st, float seed) {
    float value = 0.0;
    float amplitude = 0.5;
    for (int i = 0; i < 6; i++) {
        value += amplitude * (cnoise(st, seed) * 0.5 + 0.5);
        st *= 2.0;
        amplitude *= 0.5;
    }
    return value;
}

// Voronoi noise (softened)
vec2 random2(vec2 p) {
    return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453);
}

float voronoi(vec2 x) {
    vec2 n = floor(x);
    vec2 f = fract(x);
    float md = 8.0;
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 g = vec2(float(i), float(j));
            vec2 o = random2(n + g);
            vec2 r = g + o - f;
            float d = dot(r, r);
            md = min(md, d);
        }
    }
    return sqrt(md);
}

void main() {
    vec2 fragCoord = gl_FragCoord.xy;
    vec2 uv = fragCoord / iResolution;
    uv *= 3.0;

    // Three noise layers with different speeds (downward flow)
    vec2 uv1 = uv + vec2(0.0, iTime * 0.25);
    vec2 uv2 = uv + vec2(0.0, iTime * 0.2);
    vec2 uv3 = uv + vec2(0.0, iTime * 0.15);

    float perlinNoise1 = fbm(uv1, 0.0);
    float perlinNoise2 = fbm(uv3, 3.456);
    float voronoiNoise = voronoi(uv2 * 0.1);
    voronoiNoise = smoothstep(0.2, 0.8, voronoiNoise);

    float noiseOverlay = (perlinNoise1 * 0.6 + perlinNoise2 * 0.6) * (voronoiNoise * 0.7 + 0.7);
    noiseOverlay = smoothstep(0.2, 0.8, noiseOverlay);

    vec3 fogColor = mix(vec3(0.2, 0.2, 0.2), vec3(0.7, 0.7, 0.7), noiseOverlay);
    float fogAlpha = noiseOverlay * 0.7 * uAlpha; // Apply fade-out multiplier

    vec4 bg = vec4(0.0, 0.0, 0.0, 1.0);
    fragColor = mix(bg, vec4(fogColor, 1.0), fogAlpha);
}
"#;

            // Compile shaders
            let vertex_shader = gl.create_shader(glow::VERTEX_SHADER)
                .map_err(|e| format!("Failed to create vertex shader: {}", e))?;
            gl.shader_source(vertex_shader, vertex_source);
            gl.compile_shader(vertex_shader);
            if !gl.get_shader_compile_status(vertex_shader) {
                let log = gl.get_shader_info_log(vertex_shader);
                gl.delete_shader(vertex_shader);
                return Err(format!("Vertex shader compilation failed: {}", log));
            }

            let fragment_shader = gl.create_shader(glow::FRAGMENT_SHADER)
                .map_err(|e| format!("Failed to create fragment shader: {}", e))?;
            gl.shader_source(fragment_shader, fragment_source);
            gl.compile_shader(fragment_shader);
            if !gl.get_shader_compile_status(fragment_shader) {
                let log = gl.get_shader_info_log(fragment_shader);
                gl.delete_shader(vertex_shader);
                gl.delete_shader(fragment_shader);
                return Err(format!("Fragment shader compilation failed: {}", log));
            }

            // Link program
            let program = gl.create_program()
                .map_err(|e| format!("Failed to create program: {}", e))?;
            gl.attach_shader(program, vertex_shader);
            gl.attach_shader(program, fragment_shader);
            gl.link_program(program);
            
            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);

            if !gl.get_program_link_status(program) {
                let log = gl.get_program_info_log(program);
                gl.delete_program(program);
                return Err(format!("Program linking failed: {}", log));
            }

            // Create VAO (for modern GL compatibility)
            let vao = gl.create_vertex_array()
                .map_err(|e| format!("Failed to create VAO: {}", e))?;
            
            self.program = Some(program);
            self.vao = Some(vao);
            Ok(())
        }
    }

    /// Render fog effect with given parameters
    pub fn render(&self, gl: &Arc<glow::Context>, time: f32, resolution: [f32; 2], fade_alpha: f32) {
        if let (Some(program), Some(vao)) = (self.program, self.vao) {
            unsafe {
                gl.use_program(Some(program));
                gl.bind_vertex_array(Some(vao));

                // Set uniforms
                if let Some(loc) = gl.get_uniform_location(program, "iTime") {
                    gl.uniform_1_f32(Some(&loc), time);
                }
                if let Some(loc) = gl.get_uniform_location(program, "iResolution") {
                    gl.uniform_2_f32(Some(&loc), resolution[0], resolution[1]);
                }
                if let Some(loc) = gl.get_uniform_location(program, "uAlpha") {
                    gl.uniform_1_f32(Some(&loc), fade_alpha);
                }

                // Draw fullscreen triangle
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                
                gl.bind_vertex_array(None);
                gl.use_program(None);
            }
        }
    }

    /// Clean up GL resources
    pub fn cleanup(&mut self, gl: &Arc<glow::Context>) {
        unsafe {
            if let Some(vao) = self.vao.take() {
                gl.delete_vertex_array(vao);
            }
            if let Some(vbo) = self.vbo.take() {
                gl.delete_buffer(vbo);
            }
            if let Some(program) = self.program.take() {
                gl.delete_program(program);
            }
        }
    }
}

impl Drop for FogShaderManager {
    fn drop(&mut self) {
        // Note: Cannot call cleanup here as we don't have access to GL context
        // Resources should be cleaned up explicitly before dropping
    }
}