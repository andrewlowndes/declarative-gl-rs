precision highp float;

uniform vec2 iResolution;
uniform vec4 iMouse;
uniform samplerCube iChannel0;

out vec4 _fragColor;

void mainImage(out vec4 O, vec2 U);

void main() {
    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
    mainImage(color, gl_FragCoord.xy);
    _fragColor = color;
}

const float PI = 3.14159;

void mainImage( out vec4 fragColor, in vec2 fragCoord ) {
    float rotX = (iMouse.x / iResolution.x) * 2.0 * PI;
    float rotY = (iMouse.y / iResolution.y) * PI;

    vec2 uv = 2.5 * (fragCoord.xy - 0.5 * iResolution.xy) / iResolution.xx;

    vec3 camO = vec3(cos(rotX), cos(rotY), sin(rotX));
    vec3 camD = normalize(vec3(0)-camO);
    vec3 camR = normalize(cross(camD, vec3(0, 1, 0)));
    vec3 camU = cross(camR,camD);
    
    vec3 dir =  round(normalize(uv.x * camR + uv.y * camU + camD));
    fragColor = texture(iChannel0, dir);
}
