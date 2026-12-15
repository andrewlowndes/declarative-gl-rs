precision highp float;

uniform vec2 iResolution;
uniform vec4 iMouse;
uniform sampler2D iChannel0;
uniform sampler2D iChannel1;
uniform int iFrame;

out vec4 fragColor;

void mainImage(out vec4 O, vec2 U);

void main() {
    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
    mainImage(color, gl_FragCoord.xy);
    fragColor = color;
}

// this buffer renders buffer A when it is complete, keeping the result in the buffer until the next pass
// only needed where the geometry is dynamic to ensure a map is available whilst being recomputed
void mainImage( out vec4 fragColor, in vec2 fragCoord )
{
    ivec2 coord = ivec2(floor(fragCoord));
    Settings settings = get_settings(iResolution.xy);
    uint frame = uint(iFrame);
    
    if (frame == uint(0)) {
        fragColor = vec4(pack_2d_pos(ivec2(0)));
        return;
    }
    
    // the last frame should contain what we want to render
    if ((frame % settings.total_frames) == (settings.total_frames - uint(1))) {
        fragColor = texelFetch(iChannel0, coord, 0);
        return;
    }
    
    fragColor = texelFetch(iChannel1, coord, 0);
}
