// the curve is passed through as a uniform
uniform vec2 curve[3];
uniform vec2 iResolution;
uniform int numPoints;

vec2 linearToScreen(in vec2 pos) {
    return (pos * 2.0) - 1.0;
}

vec2 quadratic_bezier(vec2 a, vec2 b, vec2 c, float t) {
    return mix(mix(a, b, t), mix(b, c, t), t);
}

void main() {            
    // if odd just lookup the curve position and use it directly
    vec2 pos;
    
    if (gl_VertexID % 2 == 1) {
        pos = quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID - 1) / 2.0) / float(numPoints - 1));
    } else {
        pos = quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID) / 2.0) / float(numPoints - 1));
        
        // TODO: pass in aabb for the current shape so we can trim the right side as we don't need to render outside the shape
        pos.x = iResolution.x;
    }

    gl_Position = vec4(linearToScreen((pos / iResolution)), 0.0, 1.0);
}
