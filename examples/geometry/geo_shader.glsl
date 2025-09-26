// UV6(idx) gives 0,0->1,1 coordinates for a group of 6 vertices (2 trianges = 1 quad)
//
//  0,1     1,1   4-----3
//    +-----+     |   /   2
//    |     |     | /   / |
//    |     |     5   /   |
//    +-----+       0-----1
//  0,0     1,0
//vec2 UV6(int idx) { int i3=idx/3; idx-=i3*3; vec2 uv=vec2((idx&1)|(idx>>1),idx>>1); return uv+float(i3&1)*(1.-2.*uv); }
vec2 UV6(int idx) { int i3=idx/3; idx-=i3*3; ivec2 uv=ivec2(idx&1,0)|(idx>>1); return vec2(uv+(i3&1)*(1-2*uv)); }

#define FRUSTUM(l,r,b,t,n,f) mat4( 2.*(n)/((r)-(l)),0,0,0, 0,2.*(n)/((t)-(b)),0,0, ((r)+(l))/((r)-(l)),((t)+(b))/((t)-(b)), ((n)+(f))/((n)-(f)),-1, 0,0,2.*(f)*(n)/((n)-(f)),0 )
#define PIH 1.57079632679
#define THNUM 102
#define PHNUM 320

void mainGeom( out vec4 vertCoord, out vec4 vertAttrib[3], int vertIndex )
{
    vec2 idx2=vec2(vertIndex/6/THNUM,vertIndex/6%THNUM)+UV6(vertIndex);
    vec4 cs=cos((idx2/vec2(PHNUM,THNUM)).xxyy*PIH*4.-vec2(0,PIH).xyxy);
    // position, normal of torus
    vec3 n=vec3(cs.xy*cs.z,cs.w), pos=vec3(cs.xy,0)+n*.25;
    vec3 pos0 = pos;
    // rotate object
    pos.xz*=mat2( cos( iMouse.x/100. + PIH*vec4(0,1,-1,0) ) );
    pos.yz*=mat2( cos(-iMouse.y/100. + PIH*vec4(0,1,-1,0) ) );
    // zoom in/out
    pos.z -= 2.*exp2(-0.0/5000.);
    // projection
    float aspect=iResolution.y/iResolution.x;
    vertCoord = FRUSTUM(-.1,.1,-.1*aspect,.1*aspect,.1,100.)*vec4(pos,1);
    // no translations, rotations, frustum when we capture obj
    //if(iCaptureGeom!=0) vertCoord = vec4(pos0,1);
    // normal and uv -> fragment shader
    vertAttrib[0] = vec4(n,1);
    vertAttrib[1] = vec4(idx2,0,0);
}

void mainFragment( out vec4 fragColor, vec4 fragCoord, vec4 vertAttrib[3] )
{
    vec3 n  = vertAttrib[0].xyz;
    vec2 uv = vertAttrib[1].xy;  // 0,0..PHNUM,THNUM
    vec2 uvq=fract(uv); // uv of quad 0,0..1,1
    fragColor.xyz = n*.5+.5;
    fragColor.xyz *= 1.5-2.*dot(uvq-.5,uvq-.5);
    fragColor.w = 1.;
}
