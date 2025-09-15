use chrono::Utc;
use declarative_gl::*;
use image::ImageReader;
use parking_lot::Mutex;
use std::{collections::HashMap, path::Path, sync::Arc};

fn main() -> Result<(), BoxedError> {
    let i_time = Arc::new(Mutex::new(LocalArray::Float32(vec![0.0])));
    let i_resolution = Arc::new(Mutex::new(LocalArray::Float32(vec![0.0, 0.0])));
    let i_mouse = Arc::new(Mutex::new(LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0])));
    let i_frame = Arc::new(Mutex::new(LocalArray::Int32(vec![-1])));

    let window_width = Arc::new(Mutex::new(0));
    let window_height = Arc::new(Mutex::new(0));

    let mouse_previously_down = Mutex::new(false);

    let window_width_update = Arc::clone(&window_width);
    let window_height_update = Arc::clone(&window_height);
    let i_time_update = Arc::clone(&i_time);
    let i_resolution_update = Arc::clone(&i_resolution);
    let i_mouse_update = Arc::clone(&i_mouse);
    let i_frame_update = Arc::clone(&i_frame);

    let start_time = Utc::now();

    example(
        move |gl| {
            let gl = gl.as_ref();

            let mut resources = Resources::new();

            let common_code = r#"
                const float PI = 3.14159265359;

                // settings - common throughout all buffers
                struct Settings {
                    uint resolution;
                    uint num_samples;
                    uint num_frames;
                    uint total_frames;
                    uint max_value;
                };

                Settings get_settings(vec2 res) {
                    // the target width/height to cover
                    uint resolution = uint(ceil(max(res.x, res.y)));
                    
                    // the number of samples to take for each direction per frame
                    // optimal as a base of 2
                    uint num_samples = uint(4); // 4 = 16 samples per frame, halves the number of frames needed
                    
                    // frames needed per pass
                    uint num_frames = uint(ceil(log(float(resolution)) / log(float(num_samples))));
                    
                    // total frames needed before the map can be used
                    uint total_frames = num_frames * uint(2);
                    
                    // the maximum value to use as the default distance for no-hits
                    uint max_value = uint(ceil(sqrt(float(resolution * resolution) * 2.0)));

                    return Settings(
                        resolution,
                        num_samples,
                        num_frames,
                        total_frames,
                        max_value
                    );
                }

                // some methods to package a 2 16-bit int into a single 32-bit float
                float pack_2d_pos(in ivec2 pos) {
                    return uintBitsToFloat(packUnorm2x16(vec2(pos + 32727.0) / 65535.0));
                }

                ivec2 unpack_2d_pos(in float col) {
                    return ivec2(unpackUnorm2x16(floatBitsToUint(col)) * 65535.0 - 32727.0);
                }

                float dist(in ivec2 a) {
                    return length(vec2(a));
                }

                // https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-8-simulating-diffraction
                vec3 spectral(float x) {
                    vec3 col = 4.0 * (x - vec3(0.75, 0.5, 0.25));
                    return max(vec3(0.0), vec3(1.0) - col * col);
                }
            "#;

            let buffer_a_program = resources.new_shader(gl, CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"

                    const vec2 vertices[3] = vec2[3](
                        vec2(-1.0, -1.0),
                        vec2(3.0, -1.0),
                        vec2(-1.0, 3.0)
                    );

                    void main() {
                        gl_Position = vec4(vertices[gl_VertexID], 0.0, 1.0);
                    }
                    "#.to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [r#"
                    precision highp float;
                            
                    uniform vec2 iResolution;
                    uniform float iTime;
                    uniform vec4 iMouse;
                    uniform sampler2D iChannel0;
                    uniform sampler2D iChannel1;
                    uniform int iFrame;

                    out vec4 fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }

                    "#, common_code, r#"

                    // Compute the closest-distance map: https://www.shadertoy.com/view/XcVBzh
                    // could just do this once but will need to re-compute it when the scene changes
                    // or when the resolution changes (resize / fullscreen) so just keep re-computing for demo

                    bool hit_scene(in ivec2 coord) {
                        return texture(iChannel0, vec2(coord) / iResolution.y).r > 0.5;
                    }

                    void mainImage(out vec4 fragColor, in vec2 fragCoord) {
                        ivec2 coord = ivec2(floor(fragCoord));
                        ivec2 res = ivec2(iResolution.xy);
                        Settings settings = get_settings(iResolution.xy);
                        uint frame = uint(iFrame) % settings.total_frames;
                        
                        // check collision with the scene for the first frame
                        if (frame == uint(0)) {
                            //sample this pixel first and just return if we get a result
                            if (hit_scene(coord)) {
                                fragColor = vec4(uintBitsToFloat(uint(0)));
                                return;
                            }
                            
                            // otherwise branch out in each direction linearly
                            // split the sampling of each direction so we can break early in each direction
                            
                            // top
                            uint closest_top = settings.max_value;
                            uint max_top_offset = min(settings.num_samples, uint(res.y - coord.y));
                            for (uint offset=uint(1); offset<max_top_offset; offset++) {
                                if (hit_scene(coord + ivec2(0, offset))) {
                                    closest_top = offset;
                                    break;
                                }
                            }

                            // right
                            uint closest_right = settings.max_value;
                            uint max_right_offset = min(settings.num_samples, uint(res.x - coord.x));
                            for (uint offset=uint(1); offset<max_right_offset; offset++) {
                                if (hit_scene(coord + ivec2(offset, 0))) {
                                    closest_right = offset;
                                    break;
                                }
                            }

                            // bottom
                            uint closest_bottom = settings.max_value;
                            uint max_bottom_offset = min(settings.num_samples, uint(coord.y));
                            for (uint offset=uint(1); offset<max_bottom_offset; offset++) {
                                if (hit_scene(coord + ivec2(0, -offset))) {
                                    closest_bottom = offset;
                                    break;
                                }
                            }

                            // left
                            uint closest_left = settings.max_value;
                            uint max_left_offset = min(settings.num_samples, uint(coord.x));
                            for (uint offset=uint(1); offset<max_left_offset; offset++) {
                                if (hit_scene(coord + ivec2(-offset, 0))) {
                                    closest_left = offset;
                                    break;
                                }
                            }

                            fragColor = vec4(
                                uintBitsToFloat(closest_top),
                                uintBitsToFloat(closest_right),
                                uintBitsToFloat(closest_bottom),
                                uintBitsToFloat(closest_left)
                            );

                            return;
                        }
                        
                        if (frame < settings.num_frames) {
                            // jump in a binary manner over multiple frames to find the closest distance for the entire resolution
                            vec4 last_value = texelFetch(iChannel1, coord, 0);
                            uint step_amount = uint(pow(float(settings.num_samples), float(frame)));
                            
                            uint step_max_offset = settings.num_samples * step_amount;

                            // top
                            uint last_top = floatBitsToUint(last_value.r);

                            if (last_top > step_amount) {
                                uint max_offset = min(step_max_offset, uint(iResolution.y) - uint(coord.y));

                                for (uint offset=step_amount; offset<max_offset; offset+=step_amount) {
                                    vec4 top_neighbour = texelFetch(iChannel1, coord + ivec2(0, offset), 0);
                                    uint closest_top = floatBitsToUint(top_neighbour.r) + offset;

                                    if (closest_top < last_top) {
                                        last_top = closest_top;
                                        break;
                                    }
                                }
                            }

                            // right
                            uint last_right = floatBitsToUint(last_value.g);

                            if (last_right > step_amount) {
                                uint max_offset = min(step_max_offset, uint(iResolution.x) - uint(coord.x));

                                for (uint offset=step_amount; offset<max_offset; offset+=step_amount) {
                                    vec4 right_neighbour = texelFetch(iChannel1, coord + ivec2(offset, 0), 0);
                                    uint closest_right = floatBitsToUint(right_neighbour.g) + offset;

                                    if (closest_right < last_right) {
                                        last_right = closest_right;
                                        break;
                                    }
                                }
                            }

                            // bottom
                            uint last_bottom = floatBitsToUint(last_value.b);

                            if (last_bottom > step_amount) {
                                uint max_offset = min(step_max_offset, uint(coord.y));
                            
                                for (uint offset=step_amount; offset<max_offset; offset+=step_amount) {
                                    vec4 bottom_neighbour = texelFetch(iChannel1, coord + ivec2(0, -offset), 0);
                                    uint closest_bottom = floatBitsToUint(bottom_neighbour.b) + offset;

                                    if (closest_bottom < last_bottom) {
                                        last_bottom = closest_bottom;
                                        break;
                                    }
                                }
                            }

                            // left
                            uint last_left = floatBitsToUint(last_value.a);

                            if (last_left > step_amount) {
                                uint max_offset = min(step_max_offset, uint(coord.x));

                                for (uint offset=step_amount; offset<max_offset; offset+=step_amount) {
                                    vec4 left_neighbour = texelFetch(iChannel1, coord + ivec2(-offset, 0), 0);
                                    uint closest_left = floatBitsToUint(left_neighbour.a) + offset;

                                    if (closest_left < last_left) {
                                        last_left = closest_left;
                                        break;
                                    }
                                }
                            }

                            // store the accumulated closest point
                            fragColor = vec4(
                                uintBitsToFloat(last_top),
                                uintBitsToFloat(last_right),
                                uintBitsToFloat(last_bottom),
                                uintBitsToFloat(last_left)
                            );
                            
                            return;
                        }

                        // once complete, compute the quadrant closest points using the distances computed
                        frame -= settings.num_frames;

                        if (frame == uint(0)) {
                            vec4 distances = texelFetch(iChannel1, coord, 0);
                            uint top_dist = floatBitsToUint(distances.r);
                            uint right_dist = floatBitsToUint(distances.g);
                            uint bottom_dist = floatBitsToUint(distances.b);
                            uint left_dist = floatBitsToUint(distances.a);
                            
                            // top right
                            ivec2 closest_top_right;
                            float closest_top_right_dist;
                            if (top_dist < right_dist) {
                                closest_top_right = ivec2(0, int(top_dist));
                                closest_top_right_dist = float(top_dist);
                            } else {
                                closest_top_right = ivec2(int(right_dist), 0);
                                closest_top_right_dist = float(right_dist);
                            }
                            
                            int max_top_right_offset = min(res.y - coord.y, min(res.x - coord.x, int(settings.num_samples)));
                            for (int offset=1; offset<max_top_right_offset; offset++) {
                                ivec2 cell_offset = ivec2(offset, offset);
                                
                                vec4 next_cells = texelFetch(iChannel1, coord + cell_offset, 0);
                                
                                ivec2 closest_top = ivec2(0, int(floatBitsToUint(next_cells.r))) + cell_offset;
                                float closest_top_distance = dist(closest_top);

                                if (closest_top_distance < closest_top_right_dist) {
                                    closest_top_right = closest_top;
                                    closest_top_right_dist = closest_top_distance;
                                }

                                ivec2 closest_right = ivec2(int(floatBitsToUint(next_cells.g)), 0) + cell_offset;
                                float closest_right_distance = dist(closest_right);

                                if (closest_right_distance < closest_top_right_dist) {
                                    closest_top_right = closest_right;
                                    closest_top_right_dist = closest_right_distance;
                                }
                            }
                            
                            // bottom right
                            ivec2 closest_bottom_right;
                            float closest_bottom_right_dist;
                            if (bottom_dist < right_dist) {
                                closest_bottom_right = ivec2(0, -int(bottom_dist));
                                closest_bottom_right_dist = float(bottom_dist);
                            } else {
                                closest_bottom_right = ivec2(int(right_dist), 0);
                                closest_bottom_right_dist = float(right_dist);
                            }
                            
                            int max_bottom_right_offset = min(coord.y, min(res.x - coord.x, int(settings.num_samples)));
                            for (int offset=1; offset<max_bottom_right_offset; offset++) {
                                ivec2 cell_offset = ivec2(offset, -offset);
                                
                                vec4 next_cells = texelFetch(iChannel1, coord + cell_offset, 0);

                                ivec2 closest_bottom = ivec2(0, -int(floatBitsToUint(next_cells.b))) + cell_offset;
                                float closest_bottom_distance = dist(closest_bottom);

                                if (closest_bottom_distance < closest_bottom_right_dist) {
                                    closest_bottom_right = closest_bottom;
                                    closest_bottom_right_dist = closest_bottom_distance;
                                }

                                ivec2 closest_right = ivec2(int(floatBitsToUint(next_cells.g)), 0) + cell_offset;
                                float closest_right_distance = dist(closest_right);

                                if (closest_right_distance < closest_bottom_right_dist) {
                                    closest_bottom_right = closest_right;
                                    closest_bottom_right_dist = closest_right_distance;
                                }
                            }
                            
                            // bottom left
                            ivec2 closest_bottom_left;
                            float closest_bottom_left_dist;
                            if (bottom_dist < left_dist) {
                                closest_bottom_left = ivec2(0, -int(bottom_dist));
                                closest_bottom_left_dist = float(bottom_dist);
                            } else {
                                closest_bottom_left = ivec2(-int(left_dist), 0);
                                closest_bottom_left_dist = float(left_dist);
                            }
                            
                            int max_bottom_left_offset = min(coord.y, min(coord.x, int(settings.num_samples)));
                            for (int offset=1; offset<max_bottom_left_offset; offset++) {
                                ivec2 cell_offset = ivec2(-offset);
                                vec4 next_cells = texelFetch(iChannel1, coord + cell_offset, 0);

                                ivec2 closest_bottom = ivec2(0, -int(floatBitsToUint(next_cells.b))) + cell_offset;
                                float closest_bottom_distance = dist(closest_bottom);

                                if (closest_bottom_distance < closest_bottom_left_dist) {
                                    closest_bottom_left = closest_bottom;
                                    closest_bottom_left_dist = closest_bottom_distance;
                                }

                                ivec2 closest_left = ivec2(-int(floatBitsToUint(next_cells.a)), 0) + cell_offset;
                                float closest_left_distance = dist(closest_left);

                                if (closest_left_distance < closest_bottom_left_dist) {
                                    closest_bottom_left = closest_left;
                                    closest_bottom_left_dist = closest_left_distance;
                                }
                            }
                            
                            // top left
                            ivec2 closest_top_left;
                            float closest_top_left_dist;
                            if (top_dist < left_dist) {
                                closest_top_left = ivec2(0, int(top_dist));
                                closest_top_left_dist = float(top_dist);
                            } else {
                                closest_top_left = ivec2(-int(left_dist), 0);
                                closest_top_left_dist = float(left_dist);
                            }
                            
                            int max_top_left_offset = min(res.y - coord.y, min(coord.x, int(settings.num_samples)));
                            for (int offset=1; offset<max_top_left_offset; offset++) {
                                ivec2 cell_offset = ivec2(-offset, offset);
                                vec4 next_cells = texelFetch(iChannel1, coord + cell_offset, 0);

                                ivec2 closest_top = ivec2(0, int(floatBitsToUint(next_cells.r))) + cell_offset;
                                float closest_top_distance = dist(closest_top);

                                if (closest_top_distance < closest_top_left_dist) {
                                    closest_top_left = closest_top;
                                    closest_top_left_dist = closest_top_distance;
                                }

                                ivec2 closest_left = ivec2(-int(floatBitsToUint(next_cells.a)), 0) + cell_offset;
                                float closest_left_distance = dist(closest_left);

                                if (closest_left_distance < closest_top_left_dist) {
                                    closest_top_left = closest_left;
                                    closest_top_left_dist = closest_left_distance;
                                }
                            }

                            fragColor = vec4(
                                pack_2d_pos(closest_top_right),
                                pack_2d_pos(closest_bottom_right),
                                pack_2d_pos(closest_bottom_left),
                                pack_2d_pos(closest_top_left)
                            );

                            return;
                        }
                        
                        // for later frames we lookup the diagonal closest points and compare them to the existing closest point
                        int step_amount = int(pow(float(settings.num_samples), float(frame)));
                        int max_offset = step_amount * int(settings.num_samples);

                        vec4 last_closest = texelFetch(iChannel1, coord, 0);
                        
                        // top right
                        ivec2 last_top_right = unpack_2d_pos(last_closest.r);
                        float top_right_dist = dist(last_top_right);
                        int max_top_right_offset = min(min(res.y - coord.y, res.x - coord.x), max_offset);

                        for (int sample_index = step_amount; sample_index < max_top_right_offset; sample_index+=step_amount) {
                            ivec2 offset = sample_index * ivec2(1);
                            ivec2 test_top_right = unpack_2d_pos(texelFetch(iChannel1, coord + offset, 0).r) + offset;
                            float test_top_right_dist = dist(test_top_right);

                            if (test_top_right_dist < top_right_dist) {
                                last_top_right = test_top_right;
                                top_right_dist = test_top_right_dist;
                            }
                        }
                        
                        // bottom right
                        ivec2 last_bottom_right = unpack_2d_pos(last_closest.g);
                        float bottom_right_dist = dist(last_bottom_right);
                        int max_bottom_right_offset = min(min(coord.y, res.x - coord.x), max_offset);
                        
                        for (int sample_index = step_amount; sample_index < max_bottom_right_offset; sample_index+=step_amount) {
                            ivec2 offset = sample_index * ivec2(1, -1);
                            ivec2 test_bottom_right = unpack_2d_pos(texelFetch(iChannel1, coord + offset, 0).g) + offset;
                            float test_bottom_right_dist = dist(test_bottom_right);

                            if (test_bottom_right_dist < bottom_right_dist) {
                                last_bottom_right = test_bottom_right;
                                bottom_right_dist = test_bottom_right_dist;
                            }
                        }
                        
                        // bottom left
                        ivec2 last_bottom_left = unpack_2d_pos(last_closest.b);
                        float bottom_left_dist = dist(last_bottom_left);
                        int max_bottom_left_offset = min(min(coord.y, coord.x), max_offset);

                        for (int sample_index = step_amount; sample_index < max_bottom_left_offset; sample_index+=step_amount) {
                            ivec2 offset = sample_index * ivec2(-1);
                            ivec2 test_bottom_left = unpack_2d_pos(texelFetch(iChannel1, coord + offset, 0).b) + offset;
                            float test_bottom_left_dist = dist(test_bottom_left);

                            if (test_bottom_left_dist < bottom_left_dist) {
                                last_bottom_left = test_bottom_left;
                                bottom_left_dist = test_bottom_left_dist;
                            }
                        }
                        
                        // top left
                        ivec2 last_top_left = unpack_2d_pos(last_closest.a);
                        float top_left_dist = dist(last_top_left);
                        int max_top_left_offset = min(min(res.y - coord.y, coord.x), max_offset);

                        for (int sample_index = step_amount; sample_index < max_top_left_offset; sample_index+=step_amount) {
                            ivec2 offset = sample_index * ivec2(-1, 1);
                            ivec2 test_top_left = unpack_2d_pos(texelFetch(iChannel1, coord + offset, 0).a) + offset;
                            float test_top_left_dist = dist(test_top_left);

                            if (test_top_left_dist < top_left_dist) {
                                last_top_left = test_top_left;
                                top_left_dist = test_top_left_dist;
                            }
                        }

                        // store the accumulated closest point
                        fragColor = vec4(
                            pack_2d_pos(last_top_right),
                            pack_2d_pos(last_bottom_right),
                            pack_2d_pos(last_bottom_left),
                            pack_2d_pos(last_top_left)
                        );
                    }
                    "#].into_iter().collect()
                },
                ..Default::default()
            })?;

            let buffer_b_program = resources.new_shader(gl, CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"

                    const vec2 vertices[3] = vec2[3](
                        vec2(-1.0, -1.0),
                        vec2(3.0, -1.0),
                        vec2(-1.0, 3.0)
                    );

                    void main() {
                        gl_Position = vec4(vertices[gl_VertexID], 0.0, 1.0);
                    }
                    "#.to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [r#"
                    precision highp float;

                    uniform vec2 iResolution;
                    uniform float iTime;
                    uniform vec4 iMouse;
                    uniform sampler2D iChannel0;
                    uniform sampler2D iChannel1;
                    uniform int iFrame;

                    out vec4 fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }

                    "#,common_code,r#"

                    // this buffer renders buffer A when it is complete, keeping the result in the buffer until the next pass
                    // only needed where the geometry is dynamic to ensure a map is available whilst being recomputed
                    void mainImage( out vec4 fragColor, in vec2 fragCoord )
                    {
                        ivec2 coord = ivec2(floor(fragCoord));
                        Settings settings = get_settings(iResolution.xy);
                        uint frame = uint(iFrame);
                        
                        if (frame == uint(0)) {
                            fragColor = vec4(pack_2d_pos(ivec2(0)));
                            return;
                        }
                        
                        // the last frame should contain what we want to render
                        if ((frame % settings.total_frames) == (settings.total_frames - uint(1))) {
                            fragColor = texelFetch(iChannel0, coord, 0);
                            return;
                        }
                        
                        fragColor = texelFetch(iChannel1, coord, 0);
                    }
                    "#].into_iter().collect(),
                },
                ..Default::default()
            })?;

            let image_program = resources.new_shader(gl, CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"

                    const vec2 vertices[3] = vec2[3](
                        vec2(-1.0, -1.0),
                        vec2(3.0, -1.0),
                        vec2(-1.0, 3.0)
                    );

                    void main() {
                        gl_Position = vec4(vertices[gl_VertexID], 0.0, 1.0);
                    }
                    "#.to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [r#"
                    precision highp float;

                    uniform vec2 iResolution;
                    uniform float iTime;
                    uniform vec4 iMouse;
                    uniform sampler2D iChannel0;
                    uniform sampler2D iChannel1;

                    out vec4 fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }
                    "#, common_code, r#"
                    // Rendering shadows by sampling multiple rays from each pixel to an area source light
                    // Uses a closest-point map to minimize the number of samples needed
                    // Original inspiration: https://shadertoy.com/view/3tVfWc

                    const int MAX_SAMPLES = 40;
                    const int MAX_STEPS = 40;
                    const int LIGHT_SIZE = 20;
                    const float LIGHT_ATTENUATION_COEFFICIENT = 1.0;

                    struct Ray {
                        vec2 pos;
                        vec2 dir;
                    };

                    // returns true where an intersection of the scene occurs before the ray reaches the stop position
                    bool ray_scene_intersect(in Ray ray, in vec2 stop_pos) {
                        // use different channels to lookup the closest point based in the direction
                        vec2 pos = ray.pos;
                        float scale = 1.0 / iResolution.y;

                        if (ray.dir.x >= 0.0) {
                            if (ray.dir.y >= 0.0) {
                                // top right
                                for (int step_index = 0; step_index < MAX_STEPS; step_index++) {
                                    ivec2 cell_pos = ivec2(floor(pos / scale));
                                    ivec2 step_amount = unpack_2d_pos(texelFetch(iChannel1, cell_pos, 0).x);
                                    float radius = length(vec2(step_amount)) * scale;
                                    
                                    if (pos.x > stop_pos.x && pos.y > stop_pos.y) {
                                        return false;
                                    }

                                    if (radius < scale) {
                                        // hit so stop
                                        return true;
                                    }

                                    // step along on the ray direction
                                    pos += ray.dir * radius;
                                }
                            } else {
                                // bottom right
                                for (int step_index = 0; step_index < MAX_STEPS; step_index++) {
                                    ivec2 cell_pos = ivec2(floor(pos / scale));
                                    ivec2 step_amount = unpack_2d_pos(texelFetch(iChannel1, cell_pos, 0).y);
                                    float radius = length(vec2(step_amount)) * scale;
                                    
                                    if (pos.x > stop_pos.x && pos.y < stop_pos.y) {
                                        return false;
                                    }

                                    if (radius < scale) {
                                        // hit so stop
                                        return true;
                                    }

                                    // step along on the ray direction
                                    pos += ray.dir * radius;
                                }
                            }
                        } else if (ray.dir.y >= 0.0) {
                            // top left
                            for (int step_index = 0; step_index < MAX_STEPS; step_index++) {
                                ivec2 cell_pos = ivec2(floor(pos / scale));
                                ivec2 step_amount = unpack_2d_pos(texelFetch(iChannel1, cell_pos, 0).w);
                                float radius = length(vec2(step_amount)) * scale;

                                if (pos.x < stop_pos.x && pos.y > stop_pos.y) {
                                    return false;
                                }

                                if (radius < scale) {
                                    // hit so stop
                                    return true;
                                }

                                // step along on the ray direction
                                pos += ray.dir * radius;
                            }
                        } else {
                            // bottom left
                            for (int step_index = 0; step_index < MAX_STEPS; step_index++) {
                                ivec2 cell_pos = ivec2(floor(pos / scale));
                                ivec2 step_amount = unpack_2d_pos(texelFetch(iChannel1, cell_pos, 0).z);
                                float radius = length(vec2(step_amount)) * scale;

                                if (pos.x < stop_pos.x && pos.y < stop_pos.y) {
                                    return false;
                                }

                                if (radius < scale) {
                                    // hit so stop
                                    return true;
                                }

                                // step along on the ray direction
                                pos += ray.dir * radius;
                            }
                        }
                        
                        return false;
                    }

                    void mainImage(out vec4 fragColor, in vec2 fragCoord) {
                        float scale = 1.0 / iResolution.y;
                        vec2 uv = fragCoord * scale;
                        
                        // if we are inside the scene then draw it
                        float scene = texture(iChannel0, uv).r;
                        if (scene > 0.5) {
                            fragColor = vec4(vec3(scene), 1.0);
                            return;
                        }
                        
                        // light
                        vec2 light_pos = vec2(0.5);
                        
                        if(length(iMouse.xy) > 0.0) {
                            light_pos = iMouse.xy * scale;
                        }
                        
                        float light_radius = float(LIGHT_SIZE) * scale;
                        
                        // cycle the light colour over time to make it more interesting
                        vec3 light_colour = clamp(spectral(mod(iTime / 10.0, 1.0)) + 0.5, 0.0, 1.0);
                        
                        // if the pixel is inside the light source then fully illuminated
                        if (distance(uv, light_pos) < light_radius) {
                            fragColor = vec4(light_colour, 1.0);
                            return;
                        }

                        // step along the tangent of the point across the radius
                        // TODO: step along the sphere circumference instead (only makes a difference when light intersects geometry)
                        vec2 dir = normalize(light_pos - uv);
                        vec2 tangent = vec2(-dir.y, dir.x);
                        
                        vec2 start = light_pos + (tangent * light_radius);
                        vec2 end = light_pos - (tangent * light_radius);
                        
                        // TODO: vary the number of samples based on the distance from the light source since we are in a grid
                        int num_samples = MAX_SAMPLES;
                        float intensity_step = 1.0 / float(num_samples + 1);
                        
                        float intensity = 0.0;
                        
                        for (int offset=0; offset<=num_samples; offset++) {
                            vec2 target = mix(start, end, float(offset) / float(num_samples));
                            vec2 dir = normalize(target - uv);
                            
                            // project rays from the current point towards the light source
                            if (!ray_scene_intersect(Ray(uv + dir * scale, dir), target)) {
                                intensity += intensity_step * exp(-LIGHT_ATTENUATION_COEFFICIENT * (distance(target, uv) - light_radius));
                            }
                        }
                        
                        fragColor = vec4(light_colour * clamp(intensity, 0.0, 1.0), 1.0);
                    }
                    "#].into_iter().collect(),
                },
                ..Default::default()
            })?;

            let buffer_a_framebuffer_texture_1 = resources.new_mut_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba32f,
                                    datatype: TextureDataType::Float,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?;

            let buffer_a_framebuffer_texture_2 = resources.new_mut_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba32f,
                                    datatype: TextureDataType::Float,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?;

            let buffer_a_framebuffer_1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(buffer_a_framebuffer_texture_1.clone())),
                        ..Default::default()
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let buffer_a_framebuffer_2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(buffer_a_framebuffer_texture_2.clone())),
                        ..Default::default()
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let buffer_b_framebuffer_texture_1 = resources.new_mut_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba32f,
                                    datatype: TextureDataType::Float,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?;

            let buffer_b_framebuffer_texture_2 = resources.new_mut_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba32f,
                                    datatype: TextureDataType::Float,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?;

            let buffer_b_framebuffer_1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(buffer_b_framebuffer_texture_1.clone())),
                        ..Default::default()
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let buffer_b_framebuffer_2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(buffer_b_framebuffer_texture_2.clone())),
                        ..Default::default()
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let example_dir = Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let img = ImageReader::open(example_dir.join("texture.png"))?
                .decode()?
                .flipv();

            let texture = resources.new_mut_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::R8,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(img.width())),
                                    height: Some(Box::new(img.height())),
                                    source: Some(TextureSource::TypedArray(img.into_bytes())),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                    }),
                    generate_mipmap: Some(MipmapHint::Nicest),
                    ..Default::default()
                },
            )?;

            // we can vary the number of points based on approximate curve length on the screen
            let first = vec![
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(buffer_a_program.clone())),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_frame))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(texture.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_a_framebuffer_texture_2.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(buffer_a_framebuffer_1.clone())),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(buffer_b_program.clone())),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_frame))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_a_framebuffer_texture_1.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_b_framebuffer_texture_2.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(buffer_b_framebuffer_1.clone())),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(image_program.clone())),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(texture.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_b_framebuffer_texture_1.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
            ];

            let second = vec![
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(buffer_a_program)),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_frame))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(texture.clone())),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_a_framebuffer_texture_1)),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(buffer_a_framebuffer_2)),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(buffer_b_program)),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_frame))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_a_framebuffer_texture_2)),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_b_framebuffer_texture_1)),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(buffer_b_framebuffer_2)),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
                Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(image_program)),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(texture)),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Linear,
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                            (
                                "iChannel1".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(buffer_b_framebuffer_texture_2)),
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
            ];

            let rendering_loop = RenderingLoop::new_double(first, second);

            Ok((rendering_loop, resources))
        },
        |ExampleContext {
             window_size,
             mouse_pos,
             mouse_down,
             ..
         }| {
            *window_width_update.lock() = window_size.0;
            *window_height_update.lock() = window_size.1;

            let mut i_resolution_raw = i_resolution_update.lock();
            let i_resolution_value = i_resolution_raw
                .as_mut_float32()
                .ok_or("iResolution should be a float")?;
            i_resolution_value[0] = window_size.0 as f32;
            i_resolution_value[1] = window_size.1 as f32;

            // update the iResolution and iMouse based on the latest values
            if mouse_down {
                let mut i_mouse_pos_raw = i_mouse_update.lock();
                let i_mouse_pos_value = i_mouse_pos_raw
                    .as_mut_float32()
                    .ok_or("iResolution should be a float")?;
                i_mouse_pos_value[0] = mouse_pos.0 as f32;
                i_mouse_pos_value[1] = mouse_pos.1 as f32;

                if !*mouse_previously_down.lock() {
                    i_mouse_pos_value[2] = mouse_pos.0 as f32;
                    i_mouse_pos_value[3] = mouse_pos.1 as f32;
                }

                *mouse_previously_down.lock() = true;
            } else {
                *mouse_previously_down.lock() = false;
            }

            let mut i_time_raw = i_time_update.lock();
            let i_time_value = i_time_raw
                .as_mut_float32()
                .ok_or("iTime should be a float")?;
            i_time_value[0] = (Utc::now() - start_time).as_seconds_f32();

            let mut i_frame_raw = i_frame_update.lock();
            let i_frame_value = i_frame_raw
                .as_mut_int32()
                .ok_or("iFrame should be an int")?;
            i_frame_value[0] += 1;

            Ok(())
        },
    )?;

    Ok(())
}
