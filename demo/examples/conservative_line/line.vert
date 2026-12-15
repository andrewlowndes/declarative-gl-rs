in vec4 line;

uniform vec2 iResolution;
uniform vec4 iMouse;

vec2 linearToScreen(in vec2 pos) {
    return (pos * 2.0) - 1.0;
}

void main() {
    vec2 firstPoint = length(iMouse.zw) > 0.0 ? iMouse.zw / iResolution.xy : line.xy;
    vec2 secondPoint = length(iMouse.xy) > 0.0 ? iMouse.xy / iResolution.xy : line.zw;

    vec2 pos;

    if (gl_VertexID == 0) {
        pos = firstPoint;
    } else {
        pos = secondPoint;
    }
    
    gl_Position = vec4(linearToScreen(pos), 0.0, 1.0);
}
