#version 140

in vec2 v_tex_coords;
in vec4 v_color;

uniform sampler2D diffuse_tex;

out vec4 f_color;

void main() {
    vec4 texel = texture(diffuse_tex, v_tex_coords);
    vec3 base_color = texel.rgb + v_color.rgb;
    f_color = vec4(base_color, texel.a * v_color.a);
}
