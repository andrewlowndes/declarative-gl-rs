precision highp float;

uniform vec2 iResolution;
uniform vec4 iMouse;

uniform sampler2D luminanceSampler;
uniform sampler2D uSampler;
uniform sampler2D vSampler;

out vec4 fragColor;

void main() {
    vec2 uv = gl_FragCoord.xy / iResolution.xy;
    uv.y = 1.0 - uv.y; // video starts at top left so invert the y

    float luminance = texture(luminanceSampler, uv).r;
    float u = texture(uSampler, uv).r - 0.5;
    float v = texture(vSampler, uv).r - 0.5;

    // luv to rgb conversion: https://fourcc.org/fccyvrgb.php
    float red = clamp(luminance + (1.403 * v), 0.0, 1.0);
    float green = clamp(luminance - (0.344 * u) - (0.714 * v), 0.0, 1.0);
    float blue = clamp(luminance + (1.77 * u), 0.0, 1.0);

    fragColor = vec4(red, green, blue, 1.0);
}
