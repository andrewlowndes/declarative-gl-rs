
precision highp float;

uniform vec2 iResolution;
uniform vec4 iMouse;
uniform sampler2D iChannel0;
uniform sampler2D iChannel1;
uniform sampler2D iChannel2;

out vec4 fragColor;

void mainImage(out vec4 O, vec2 U);

void main() {
    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
    mainImage(color, gl_FragCoord.xy);
    fragColor = color;
}

// Shaderoo supports multiple render targets - here's how to use them:
// up to 3 additional rendertargts are available:
// use FragColor1, FragColor2 and FragColor3 to store extra rendertargets
// and reference them as textures by "Buff_A:1"..."Buff_A:3" (Buff_A:0 is equal to Buff_A)

void mainImage( out vec4 fragColor, in vec2 fragCoord )
{
    vec2 uv=fragCoord.xy/iResolution.xy;
    fragColor=texture(iChannel0,uv);
    if(uv.x>.33) fragColor=texture(iChannel1,uv);
    if(uv.x>.66) fragColor=texture(iChannel2,uv);
    fragColor.w=1.;
}
