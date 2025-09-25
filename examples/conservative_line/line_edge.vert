uniform vec2 iResolution;
uniform vec2 iFrameRes;
uniform vec4 iMouse;

in vec4 line;

vec2 linearToScreen(in vec2 pos) {
    return (pos * 2.0) - 1.0;
}

void main() {
    vec2 firstPoint = length(iMouse.zw) > 0.0 ? iMouse.zw / iResolution.xy : line.xy;
    vec2 secondPoint = length(iMouse.xy) > 0.0 ? iMouse.xy / iResolution.xy : line.zw;

    vec2 pixelSize = 1.0 / iFrameRes;
    vec2 extra = pixelSize * 0.7072; // 0.707106781187; // sqrt(1/2) to cover diagonal

    // extend each line across their direction enough to definitely cover a pixel
    vec2 dir = normalize(secondPoint - firstPoint);

    firstPoint += -dir * extra;
    secondPoint += dir * extra;

    vec2 norm = normalize(vec2(firstPoint.y - secondPoint.y, secondPoint.x - firstPoint.x));
    vec2 offset = norm * extra;

    vec2 pos;
    switch (gl_VertexID) {
        case 0:
            pos = firstPoint - offset;
            break;
        case 1:
            pos = firstPoint + offset;
            break;
        case 2:
            pos = secondPoint - offset;
            break;
        case 3:
            pos = secondPoint + offset;
            break;
    }

    gl_Position = vec4(linearToScreen(pos), 0.0, 1.0);
}
