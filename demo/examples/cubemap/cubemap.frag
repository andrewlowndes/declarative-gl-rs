precision highp float;

uniform vec2 iResolution;

void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d );

// render to all 6 faces at the same time by storing each face in a different layer
// note that this is slower than rendering each face separately (which can be done concurrently)
layout(location = 0) out vec4 _positiveXColor;
layout(location = 1) out vec4 _negativeXColor;
layout(location = 2) out vec4 _positiveYColor;
layout(location = 3) out vec4 _negativeYColor;
layout(location = 4) out vec4 _positiveZColor;
layout(location = 5) out vec4 _negativeZColor;

const vec3 _LEFT_TOP_FRONT = vec3(-1.0, 1.0, -1.0);
const vec3 _LEFT_TOP_BACK = vec3(-1.0, 1.0, 1.0);
const vec3 _RIGHT_TOP_FRONT = vec3(1.0, 1.0, -1.0);
const vec3 _RIGHT_TOP_BACK = vec3(1.0, 1.0, 1.0);
const vec3 _LEFT_BOTTOM_FRONT = vec3(-1.0, -1.0, -1.0);
const vec3 _LEFT_BOTTOM_BACK = vec3(-1.0, -1.0, 1.0);
const vec3 _RIGHT_BOTTOM_FRONT = vec3(1.0, -1.0, -1.0);
const vec3 _RIGHT_BOTTOM_BACK = vec3(1.0, -1.0, 1.0);

void main() {
    vec4 positiveXColor = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 negativeXColor = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 positiveYColor = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 negativeYColor = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 positiveZColor = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 negativeZColor = vec4(0.0, 0.0, 0.0, 1.0);

    vec3 ro = vec3(0.0);

    vec2 uv = gl_FragCoord.xy / iResolution;
    
    vec3 positiveXDir = normalize(mix(mix(_RIGHT_TOP_BACK, _RIGHT_TOP_FRONT, uv.x ), mix(_RIGHT_BOTTOM_BACK, _RIGHT_BOTTOM_FRONT, uv.x), uv.y));
    mainCubemap(positiveXColor, gl_FragCoord.xy, ro, positiveXDir);
    
    vec3 negativeXDir = normalize(mix(mix(_LEFT_TOP_FRONT, _LEFT_TOP_BACK, uv.x ), mix(_LEFT_BOTTOM_FRONT, _LEFT_BOTTOM_BACK, uv.x), uv.y));
    mainCubemap(negativeXColor, gl_FragCoord.xy, ro, negativeXDir);
    
    vec3 positiveYDir = normalize(mix(mix(_LEFT_TOP_FRONT, _RIGHT_TOP_FRONT, uv.x ), mix(_LEFT_TOP_BACK, _RIGHT_TOP_BACK, uv.x), uv.y));
    mainCubemap(positiveYColor, gl_FragCoord.xy, ro, positiveYDir);
    
    vec3 negativeYDir = normalize(mix(mix(_LEFT_BOTTOM_BACK, _RIGHT_BOTTOM_BACK, uv.x ), mix(_LEFT_BOTTOM_FRONT, _RIGHT_BOTTOM_FRONT, uv.x), uv.y));
    mainCubemap(negativeYColor, gl_FragCoord.xy, ro, negativeYDir);
    
    vec3 positiveZDir = normalize(mix(mix(_LEFT_TOP_BACK, _RIGHT_TOP_BACK, uv.x ), mix(_LEFT_BOTTOM_BACK, _RIGHT_BOTTOM_BACK, uv.x), uv.y));
    mainCubemap(positiveZColor, gl_FragCoord.xy, ro, positiveZDir);
    
    vec3 negativeZDir = normalize(mix(mix(_RIGHT_TOP_FRONT, _LEFT_TOP_FRONT, uv.x ), mix(_RIGHT_BOTTOM_FRONT, _LEFT_BOTTOM_FRONT, uv.x), uv.y));
    mainCubemap(negativeZColor, gl_FragCoord.xy, ro, negativeZDir);

    _positiveXColor = positiveXColor;
    _negativeXColor = negativeXColor;
    _positiveYColor = positiveYColor;
    _negativeYColor = negativeYColor;
    _positiveZColor = positiveZColor;
    _negativeZColor = negativeZColor;
}

void mainCubemap( out vec4 fragColor, in vec2 fragCoord, in vec3 rayOri, in vec3 rayDir ) {
    vec3 col = 0.5 + 0.5*rayDir;
    fragColor = vec4(col,1.0);
}
