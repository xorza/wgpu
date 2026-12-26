#version 330 core
#extension GL_ARB_shading_language_packing : require

void main() {
    int i = 0;
    ivec2 i2_ = ivec2(0);
    ivec3 i3_ = ivec3(0);
    ivec4 i4_ = ivec4(0);
    uint u = 0u;
    uvec2 u2_ = uvec2(0u);
    uvec3 u3_ = uvec3(0u);
    uvec4 u4_ = uvec4(0u);
    vec2 f2_ = vec2(0.0);
    vec4 f4_ = vec4(0.0);
    vec2 _e23 = f2_;
    u = packHalf2x16(_e23);
    ivec4 _e25 = i4_;
    u = uint((_e25[0] & 0xFF) | ((_e25[1] & 0xFF) << 8) | ((_e25[2] & 0xFF) << 16) | ((_e25[3] & 0xFF) << 24));
    uvec4 _e27 = u4_;
    u = (_e27[0] & 0xFFu) | ((_e27[1] & 0xFFu) << 8) | ((_e27[2] & 0xFFu) << 16) | ((_e27[3] & 0xFFu) << 24);
    uint _e29 = u;
    f4_ = (vec4(ivec4(_e29 << 24, _e29 << 16, _e29 << 8, _e29) >> 24) / 127.0);
    uint _e31 = u;
    f4_ = (vec4(_e31 & 0xFFu, _e31 >> 8 & 0xFFu, _e31 >> 16 & 0xFFu, _e31 >> 24) / 255.0);
    uint _e33 = u;
    f2_ = (vec2(ivec2(_e33 << 16, _e33) >> 16) / 32767.0);
    uint _e35 = u;
    f2_ = (vec2(_e35 & 0xFFFFu, _e35 >> 16) / 65535.0);
    uint _e37 = u;
    f2_ = unpackHalf2x16(_e37);
    vec2 _e39 = f2_;
    f2_ = unpackHalf2x16(packHalf2x16(_e39));
    return;
}

