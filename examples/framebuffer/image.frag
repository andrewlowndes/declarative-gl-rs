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
