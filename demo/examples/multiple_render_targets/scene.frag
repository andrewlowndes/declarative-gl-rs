precision highp float;

uniform vec2 iResolution;
uniform vec4 iMouse;
uniform sampler2D iChannel0;

layout(location = 0) out vec4 fragColor;
layout(location = 1) out vec4 FragColor1;
layout(location = 2) out vec4 FragColor2;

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

mat2 MROT(float ang) { return mat2(cos(ang),sin(ang),-sin(ang),cos(ang)); }

float dist(vec3 pos)
{
    pos+=textureLod(iChannel0,pos.xy*.35,0.).xyz*.01;
    pos+=textureLod(iChannel0,pos.yz*.35,0.).xyz*.01;
    pos+=textureLod(iChannel0,pos.zx*.35,0.).xyz*.01;
    float R=.5;
    float r=.2;
    float d=1000.,d2;
    pos.yz*=MROT(1.57*.5);
    pos.x-=R*.5;
    d2=length(pos-vec3(normalize(pos.xy)*R,0))-r;
    d=min(d,d2);
    pos.x+=R;
    pos.yz*=MROT(1.57);
    d2=length(pos-vec3(normalize(pos.xy)*R,0))-r;
    d=min(d,d2);
    return d;
}

float march(inout vec3 pos, vec3 dir)
{
    float eps=0.001;
    for(int i=0;i<100;i++)
    {
        float d=dist(pos);
        pos+=dir*d*.7;
        if (d<eps) return 1.0;
    }
    return 0.0;
}

vec3 grad(vec3 pos)
{
    vec3 delta=vec3(.01,0,0);
    return vec3(
        dist(pos+delta.xyz)-dist(pos-delta.xyz),
        dist(pos+delta.zxy)-dist(pos-delta.zxy),
        dist(pos+delta.yzx)-dist(pos-delta.yzx)
        )/(delta.x*2.);
}

void mainImage( out vec4 fragColor, in vec2 fragCoord )
{
    vec2 sc=(fragCoord.xy-iResolution.xy*.5)/iResolution.x;
    vec3 pos=vec3(0,0,2.2);
    vec3 dir=normalize(vec3(sc,-1));
    pos+=dir*.001;
    pos.xy=MROT(iMouse.x/iResolution.x*6.)*pos.xy;
    pos.yz=MROT(iMouse.y/iResolution.x*6.)*pos.yz;
    dir.xy=MROT(iMouse.x/iResolution.x*6.)*dir.xy;
    dir.yz=MROT(iMouse.y/iResolution.x*6.)*dir.yz;
    float hit=march(pos,dir);
    vec3 n=normalize(grad(pos));
    float ao=1.; for(float sc=1.;sc>.01;sc*=.5) ao*=.7+.3*clamp(dist(pos+n*sc)/sc,0.,1.);
    fragColor=vec4(ao,ao,ao,1);
    FragColor1=vec4(n*.5+.5,1);
    FragColor2=vec4(pos,1);
}
