precision highp float;

// port of 3D Flame by wyatt: https://www.shadertoy.com/view/tc2XRw

uniform vec2 iResolution;
uniform int iFrame;
uniform samplerCube iChannel0;

out vec4 _fragColor;

void mainImage(out vec4 O, vec2 U);

void main() {
    vec4 color = vec4(1e20);
    mainImage(color, gl_FragCoord.xy);
    _fragColor = color;
}

#define R iResolution.xy
#define Main void mainImage(out vec4 Q, in vec2 U)
#define R3 vec3(100)
float d1 (vec3 U) {
    U = floor(U);
    return U.x+U.y*R3.x+U.z*R3.x*R3.y;
}
vec3 d3 (float i) {
    return vec3(mod(i,R3.x) , mod(floor(i/R3.x),R3.y), floor(i/R3.x/R3.y));
}
vec2 d2 (vec3 U) {
    //U = clamp(U,vec3(0),R3);
    U = mod(U,R3);
    float i = d1(U);
    return vec2(mod(i,1000.),floor(i/1000.));
}
vec3 d3 (vec2 u) {
    u = floor(u);
    float i = u.x+u.y*1000.;
    return d3(i);
}

vec4 TX (vec2 U, int i) {
    ivec3 p = ivec3(U,i);
    vec2 x = vec2(p-512) + 0.5;
    vec3 d;
        if (p.z==0){     d = vec3( 512,-x.y,-x.x);
    } else if (p.z==1){     d = vec3( x.x, 512, x.y);
    } else if (p.z==2){     d = vec3( x.x,-x.y, 512);
    } else if (p.z==3){     d = vec3(-512,-x.y, x.x);
    } else if (p.z==4){     d = vec3( x.x,-512,-x.y);
    } else if (p.z==5){     d = vec3(-x.x,-x.y,-512);
    } else d = vec3(0);
    return texture(iChannel0,d);
}
vec4 TX (vec3 v, int i) {
    return TX(d2(v),i);
}
vec4 LN (vec3 u, int i) {
    vec3 f = floor(u);
    vec3 c = ceil(u);
    #define G(_) TX(_, i);
    vec4 _000 = G(vec3(f));
    vec4 _001 = G(vec3(f.xy,c.z));
    vec4 _010 = G(vec3(f.x,c.y,f.z));
    vec4 _011 = G(vec3(f.x,c.yz));
    vec4 _100 = G(vec3(c.x,f.yz));
    vec4 _101 = G(vec3(c.x,f.y,c.z));
    vec4 _110 = G(vec3(c.xy,f.z));
    vec4 _111 = G(vec3(c));
    vec4 _00 = mix(_000,_001,fract(u.z));
    vec4 _01 = mix(_010,_011,fract(u.z));
    vec4 _10 = mix(_100,_101,fract(u.z));
    vec4 _11 = mix(_110,_111,fract(u.z));
    vec4 _0 = mix(_00,_01,fract(u.y));
    vec4 _1 = mix(_10,_11,fract(u.y));
    return mix(_0,_1,fract(u.x));
}
Main {
    Q = vec4(0.0);
    if (iFrame %4>0)discard;
    for (float i = 0.; i < 100.; i++) {
        Q += .02*LN(vec3(U/R.y*100.,i),1);
    }
}
