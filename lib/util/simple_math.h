#pragma once

#include <cmath>

namespace notch::util {

struct Vec2 { float x = 0, y = 0; };
struct Vec3 { float x = 0, y = 0, z = 0; };
struct Vec4 { float x = 0, y = 0, z = 0, w = 0; };

struct Mat4 {
    float m[16] = {
        1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1
    };
};

inline Mat4 identity_mat4() { return Mat4{}; }

inline Mat4 ortho(float left, float right, float bottom, float top, float near_z, float far_z) {
    Mat4 r = identity_mat4();
    const float rl = right - left, tb = top - bottom, fn = far_z - near_z;
    r.m[0]  = 2.0f / rl;
    r.m[5]  = 2.0f / tb;
    r.m[10] = -2.0f / fn;
    r.m[12] = -(right + left) / rl;
    r.m[13] = -(top + bottom) / tb;
    r.m[14] = -(far_z + near_z) / fn;
    return r;
}

inline Mat4 translate(const Mat4& m, float x, float y, float z) {
    Mat4 r = m;
    r.m[12] = m.m[0]*x + m.m[4]*y + m.m[8]*z  + m.m[12];
    r.m[13] = m.m[1]*x + m.m[5]*y + m.m[9]*z  + m.m[13];
    r.m[14] = m.m[2]*x + m.m[6]*y + m.m[10]*z + m.m[14];
    r.m[15] = m.m[3]*x + m.m[7]*y + m.m[11]*z + m.m[15];
    return r;
}

inline Mat4 scale(const Mat4& m, float x, float y, float z) {
    Mat4 r = m;
    r.m[0]  *= x; r.m[4]  *= y; r.m[8]  *= z;
    r.m[1]  *= x; r.m[5]  *= y; r.m[9]  *= z;
    r.m[2]  *= x; r.m[6]  *= y; r.m[10] *= z;
    r.m[3]  *= x; r.m[7]  *= y; r.m[11] *= z;
    return r;
}

constexpr float PI = 3.14159265358979323846f;

inline float radians(float deg) { return deg * PI / 180.0f; }
inline float clamp(float v, float lo, float hi) { return v < lo ? lo : (v > hi ? hi : v); }
inline float lerp(float a, float b, float t) { return a + (b - a) * t; }

} // namespace notch::util
