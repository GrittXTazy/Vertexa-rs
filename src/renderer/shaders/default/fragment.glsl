#version 140

in vec3 v_world_pos;
in vec3 v_normal;
in vec2 v_tex_coords;
in vec4 v_color;

<<<<<<< Updated upstream:src/renderer/shaders/default/fragment.glsl
out vec4 color;

=======
>>>>>>> Stashed changes:src/renderer/shaders/default_fragment_shader.glsl
uniform vec3 u_light;
uniform vec3 u_light_color;
uniform float u_light_intensity;
uniform vec3 u_sun_direction;
uniform vec3 u_sun_color;
uniform float u_sun_intensity;
uniform sampler2D diffuse_tex;
uniform sampler2D normal_tex;

out vec4 f_color;

void main() {
    vec3 n = normalize(v_normal);
    vec3 l = normalize(u_light - v_world_pos);
    float diffuse = max(dot(n, l), 0.0);
    float sun_diffuse = max(dot(n, normalize(u_sun_direction)), 0.0);

    vec4 texel = texture(diffuse_tex, v_tex_coords);
    vec3 base_color = texel.rgb + v_color.rgb;
    vec3 ambient = 0.15 * base_color;
    vec3 lit = ambient
        + diffuse * base_color * u_light_color * u_light_intensity
        + sun_diffuse * base_color * u_sun_color * u_sun_intensity * 0.2;

<<<<<<< Updated upstream:src/renderer/shaders/default/fragment.glsl
    float diffuse = max(dot(real_normal, normalize(u_light)), 0.0);

    vec3 camera_dir = normalize(-v_position);
    vec3 half_direction = normalize(normalize(u_light) + camera_dir);
    float specular = pow(max(dot(half_direction, real_normal), 0.0), 16.0);

    color = vec4(ambient_color + diffuse * diffuse_color + specular * specular_color, 1.0);
}
=======
    f_color = vec4(lit, texel.a * v_color.a);
}
>>>>>>> Stashed changes:src/renderer/shaders/default_fragment_shader.glsl
