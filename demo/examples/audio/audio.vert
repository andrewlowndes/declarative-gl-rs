uniform int frame_start;
uniform float sample_rate;

out vec2 samples;

const float PI = 3.14159;
const float TAU = 2.0 * PI;

void main() {
    float time = float(frame_start + gl_VertexID) / sample_rate;
    float value = sin(TAU * 440.0 * time) * exp(-3.0 * time);

    // use the same value for both channels for now
    samples = vec2(value);
}
