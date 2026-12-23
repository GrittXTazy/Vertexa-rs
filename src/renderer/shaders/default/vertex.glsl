#version 140

in vec3 position;
in vec2 tex_coords;

in vec4 model_0;
in vec4 model_1;
in vec4 model_2;
in vec4 model_3;
in vec4 color;

uniform mat4 view;
uniform mat4 perspective;

out vec2 v_tex_coords;
out vec4 v_color;

void main() {
    mat4 model = mat4(model_0, model_1, model_2, model_3);
    vec4 world_pos = model * vec4(position, 1.0);

    gl_Position = perspective * view * world_pos;
    v_tex_coords = tex_coords;
    v_color = color;
}
