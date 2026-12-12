#version 450

layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 out_color;

layout(set = 0, binding = 0) uniform sampler2D scene;

layout(push_constant) uniform PC {
    vec4 grade;
} pc;

vec3 saturate_rgb(vec3 c, float s) {
    float r = (0.213 + 0.787 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 - 0.072 * s) * c.b;
    float g = (0.213 - 0.213 * s) * c.r + (0.715 + 0.285 * s) * c.g + (0.072 - 0.072 * s) * c.b;
    float b = (0.213 - 0.213 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 + 0.928 * s) * c.b;
    return vec3(r, g, b);
}

vec3 hue_rotate(vec3 c, float angle) {
    float cs = cos(angle);
    float sn = sin(angle);
    float r = (0.213 + cs * 0.787 - sn * 0.213) * c.r
        + (0.715 - cs * 0.715 - sn * 0.715) * c.g
        + (0.072 - cs * 0.072 + sn * 0.928) * c.b;
    float g = (0.213 - cs * 0.213 + sn * 0.143) * c.r
        + (0.715 + cs * 0.285 + sn * 0.140) * c.g
        + (0.072 - cs * 0.072 - sn * 0.283) * c.b;
    float b = (0.213 - cs * 0.213 - sn * 0.787) * c.r
        + (0.715 - cs * 0.715 + sn * 0.715) * c.g
        + (0.072 + cs * 0.928 + sn * 0.072) * c.b;
    return vec3(r, g, b);
}

void main() {
    vec4 tex = texture(scene, v_uv);
    vec3 c = saturate_rgb(tex.rgb, pc.grade.x);
    c = (c - 0.5) * pc.grade.y + 0.5;
    c = hue_rotate(c, pc.grade.z);
    out_color = vec4(clamp(c, 0.0, 1.0), tex.a);
}
