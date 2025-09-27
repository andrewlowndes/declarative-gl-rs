precision mediump float;

in vec3 varying_color;

out vec4 color;

void main() {
    color = vec4(varying_color, 1.0);
}
