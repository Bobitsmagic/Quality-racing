#version 150 core
in vec4 a_pos;
in vec4 a_normal;
in vec4 a_color;
out vec4 v_color;
out vec4 v_normal;

uniform mat4 u_model_view_proj;
uniform mat4 u_model;

void main() {
    v_color = a_color;
    v_normal = u_model * a_normal;

    gl_Position = u_model_view_proj * a_pos;
}
