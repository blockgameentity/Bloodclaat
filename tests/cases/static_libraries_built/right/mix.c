#include <math.h>
#include <stddef.h>
#include <stdint.h>

static uint32_t turn(uint32_t x) { return x >> 5 | x << 27; }

uint32_t right_2_mix(uint32_t a, uint32_t b) { return turn(a) + b; }

double right_2_length(const double *p, size_t n) {
    double sum = 0;
    for (size_t i = 0; i < n; i++) sum = hypot(sum, p[i]);
    return sum;
}
