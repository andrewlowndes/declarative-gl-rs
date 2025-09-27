uniform vec2 iResolution;
uniform float max_width;
uniform int winding;

in vec4 line;

flat out int varying_frontface;
flat out vec4 varying_line;

vec2 linearToScreen(in vec2 pos) {
    return (pos * 2.0) - 1.0;
}

void main() {
    vec2 pos;

    // TODO: this could be more tightly packed to the line
    float top = ceil(max(line.y, line.w));
    float left = min(line.x, line.z) - 0.5;
    float bottom = floor(min(line.y, line.w));
    float right = max_width;

    switch (gl_VertexID) {
        case 0:
            pos = vec2(left, bottom);
            break;
        case 1:
            pos = vec2(right, bottom);
            break;
        case 2:
            pos = vec2(left, top);
            break;
        case 3:
            pos = vec2(right, top);
            break;
    }
    
    // line must be ccw since we are using tests that test orientation
    // note: could rely on the face direction and change the returned points above instead of using a varying
    if (line.y > line.w) {
        varying_line = line.zwxy;
        varying_frontface = -1 * winding;
    } else {
        varying_line = line;
        varying_frontface = 1 * winding;
    }
    
    gl_Position = vec4(linearToScreen(pos / iResolution), 0.0, 1.0);
}
