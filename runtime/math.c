#include <math.h>
#include <stdint.h>

#define ONE(n) double bc_##n(double x) { return n(x); } float bc_##n##f(float x) { return n##f(x); }
#define TWO(n) double bc_##n(double x, double y) { return n(x, y); } float bc_##n##f(float x, float y) { return n##f(x, y); }

ONE(sin)
ONE(cos)
ONE(tan)
ONE(asin)
ONE(acos)
ONE(atan)
ONE(sinh)
ONE(cosh)
ONE(tanh)
ONE(asinh)
ONE(acosh)
ONE(exp)
ONE(exp2)
ONE(expm1)
ONE(log)
ONE(log1p)
ONE(log2)
ONE(log10)
TWO(atan2)
TWO(pow)
TWO(hypot)

/* Rust links its own `cbrt`, which is correctly rounded; glibc's can be one unit off. */

/* Whether the cube root of `x > 0` lies below the midpoint of `y` and the float above it. The
   midpoint is `m * 2^(ye - 54)` with `m` odd, so its cube is never `x` itself. */
static int above(double y, double x) {
    int ye, xe;
    uint64_t m = 2 * (uint64_t)ldexp(frexp(y, &ye), 53) + 1;
    uint64_t of = (uint64_t)ldexp(frexp(x, &xe), 53);
    unsigned __int128 square = (unsigned __int128)m * m;
    unsigned __int128 low = (unsigned __int128)(uint64_t)square * m;
    unsigned __int128 cube_over_2_64 = (square >> 64) * m + (low >> 64);
    return (uint64_t)(cube_over_2_64 >> (xe - 3 * ye + 109 - 64)) >= of;
}

double bc_cbrt(double x) {
    if (x == 0 || !isfinite(x))
        return cbrt(x);
    double a = fabs(x), y = cbrt(a);
    while (!above(y, a))
        y = nextafter(y, INFINITY);
    while (above(nextafter(y, 0), a))
        y = nextafter(y, 0);
    return copysign(y, x);
}

float bc_cbrtf(float x) { return (float)bc_cbrt(x); }
