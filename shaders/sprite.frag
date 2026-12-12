#version 450

layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 2) in float v_tex;
layout(location = 3) in vec2 v_spos;
layout(location = 4) flat in vec2 v_clip;

layout(location = 0) out vec4 out_color;

layout(set = 0, binding = 0) uniform sampler2D atlas;
layout(set = 0, binding = 1) uniform sampler2D font_tex;

void main() {
    if (v_clip.x > 0.5 && v_clip.x < 1.5) {
        float e = max(v_clip.y, 0.001);
        if (v_spos.x < 0.0 || v_spos.y < 0.0 || (v_spos.x + v_spos.y) / e > 1.0) {
            discard;
        }
    } else if (v_clip.x > 1.5) {
        float e = v_clip.y;
        float s = v_spos.x + v_spos.y;
        if (v_spos.x < 0.0 || v_spos.y < 0.0 || s < e || s > e + 240.0) {
            discard;
        }
        vec2 p0 = vec2(e * 0.5);
        vec2 axis = vec2(120.0);
        float t = clamp(dot(v_spos - p0, axis) / dot(axis, axis), 0.0, 1.0);
        vec3 c0 = vec3(1.0);
        vec3 c1 = vec3(153.0 / 255.0);
        vec3 c2 = vec3(238.0 / 255.0);
        vec3 rgb = t < 0.6 ? mix(c0, c1, t / 0.6) : mix(c1, c2, (t - 0.6) / 0.4);
        vec4 col = vec4(rgb, 1.0) * v_color;
        col.rgb *= col.a;
        out_color = col;
        return;
    }

    vec4 tex = v_tex < 0.5 ? texture(atlas, v_uv) : texture(font_tex, v_uv);
    vec4 col = tex * v_color;
    col.rgb *= col.a;
    out_color = col;
}
