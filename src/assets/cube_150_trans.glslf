#version 150 core
in vec4 v_color;
in vec4 v_normal;
out vec4 o_Color;
// uniform sampler2D t_color;

const vec3 AMBIENT_DIRECTION = normalize(vec3(1.0, 2.0, 4.0));
void main() {
    // vec4 tex = texture(t_color, v_TexCoord);
    // float blend = dot(v_TexCoord-vec2(0.5,0.5), v_TexCoord-vec2(0.5,0.5));
    // o_Color = mix(tex, vec4(0.0,0.0,0.0,0.0), blend*1.0);

    vec3 normal = normalize(v_normal.xyz);

    float ambient = dot(normal, AMBIENT_DIRECTION) * 0.5 + 0.5;

    if (v_color.w == 0.0) {
        discard;
    }
    o_Color = v_color * ambient;
}
