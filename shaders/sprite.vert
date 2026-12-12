#version 450

layout(location = 0) in vec2 in_pos;
layout(location = 1) in vec2 in_uv;
layout(location = 2) in vec4 in_color;
layout(location = 3) in float in_tex;

layout(location = 0) out vec2 v_uv;
layout(location = 1) out vec4 v_color;
layout(location = 2) out float v_tex;
layout(location = 3) out vec2 v_spos;
layout(location = 4) flat out vec2 v_clip;

layout(push_constant) uniform PC {
    vec2 screen;
    vec2 shake;
    vec4 clip;
} pc;

void main() {
    vec2 p = in_pos + pc.shake;
    gl_Position = vec4(
        p.x / pc.screen.x * 2.0 - 1.0,
        p.y / pc.screen.y * 2.0 - 1.0,
        0.0,
        1.0
    );
    v_uv = in_uv;
    v_color = in_color;
    v_tex = in_tex;
    v_spos = in_pos;
    v_clip = pc.clip.xy;
}
