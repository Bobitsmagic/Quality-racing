#version 150 core
in vec4 a_pos;
in vec4 a_normal;
in vec4 a_color;
out vec4 v_color;
out vec4 v_normal;

uniform mat4 u_model_view_proj;
void main() {
    v_color = a_color;
    v_normal = a_normal;

    
    vec4 test = u_model_view_proj * a_pos;
    // test.x = 0.5;
    gl_Position = vec4(test.x, test.y, test.z, test.w);
}
