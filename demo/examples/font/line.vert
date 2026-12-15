uniform vec2 iResolution;
in vec4 line;

vec2 linearToScreen(in vec2 pos) {
    return (pos * 2.0) - 1.0;
}

void main() {
    vec2 pos;

    switch (gl_VertexID) {
        case 0:
            pos = line.xy / iResolution;
            pos.x = 1.0;
            break;
        case 1:
            pos = line.xy / iResolution;
            break;
        case 2:
            pos = line.zw / iResolution;
            pos.x = 1.0;
            break;
        case 3:
            pos = line.zw / iResolution;
            break;
    }

    gl_Position = vec4(linearToScreen(pos), 0.0, 1.0);
}
