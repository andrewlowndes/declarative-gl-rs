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
