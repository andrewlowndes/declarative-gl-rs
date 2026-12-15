precision highp float;

// port of 3D Flame by wyatt: https://www.shadertoy.com/view/tc2XRw

uniform vec2 iResolution;
uniform samplerCube iChannel0;
uniform int iFrame;
uniform vec3 corners[4];

void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d );

out vec4 outColor;

void main() {
    vec4 fragColor = vec4(1e20);

    vec3 ro = vec3(0.0);
    vec2 uv = gl_FragCoord.xy / iResolution.xy;
    
    vec3 dir = normalize(mix(mix(corners[0], corners[1], uv.x ), mix(corners[2], corners[3], uv.x), uv.y));
    mainCubemap(fragColor, gl_FragCoord.xy, ro, dir);
    
    outColor = fragColor;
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

int face (vec3 dir){
    if        (dir.x>max(abs(dir.y),abs(dir.z))){
        return 0;
    } else if (dir.y>max(abs(dir.z),abs(dir.x))){
        return 1;
    } else if (dir.z>max(abs(dir.x),abs(dir.y))){
        return 2;
    } else if (-dir.x>max(abs(dir.y),abs(dir.z))){
        return 3;
    } else if (-dir.y>max(abs(dir.z),abs(dir.x))){
        return 4;
    } else if (-dir.z>max(abs(dir.x),abs(dir.y))){
        return 5;
    } else return -1;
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
vec4 T (vec3 v, int i) {
    if (iFrame%8==0) {
        v -= TX(v,0).xyz;
        v -= LN(v,0).xyz;
        v -= LN(v,0).xyz;
        v -= LN(v,0).xyz;
        v -= TX(v,0).xyz;
        v -= LN(v,0).xyz;
        v -= LN(v,0).xyz;
        v -= LN(v,0).xyz;
        return LN(v,i);
    } else return TX(v,i);
}
void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d )
{
    int f = face(d);
    if (f > 1||U.x>=1000.||U.y>=1000.) discard;
    vec3 v = d3(U);
    if (f == 0) {
        Q = T(v,0);
        vec4 px = T(v+vec3(1,0,0),0);
        vec4 nx = T(v-vec3(1,0,0),0);
        vec4 py = T(v+vec3(0,1,0),0);
        vec4 ny = T(v-vec3(0,1,0),0);
        vec4 pz = T(v+vec3(0,0,1),0);
        vec4 nz = T(v-vec3(0,0,1),0);
        //Q.w = 1./6.*(px+nx+py+ny+pz+nz).w;
        if (iFrame%2==0)
        Q.w -= 1./2.*(px.x-nx.x+py.y-ny.y+pz.z-nz.z);
        else 
        Q.xyz -= 1./2.*vec3(px.w-nx.w,py.w-ny.w,pz.w-nz.w);
        Q.y += .01*T(v,1).w;
        if (v.x<1.||R3.x-v.x<2.||
            v.y<1.||R3.y-v.y<2.||
            v.z<1.||R3.z-v.z<2.) Q.xyz *= 0.;
    } else if (f == 1) {
        Q = T(v,1);
        Q *= 1.-.005*(4.-vec4(1,2,3,4));
        Q = mix(Q,length(Q)*vec4(1./sqrt(4.)),.01);
        {
            if (length(v - vec3(.5,.1,.5)*R3) < 10.) Q = 2.*vec4(5,1,0,1);
        }
    }
}
