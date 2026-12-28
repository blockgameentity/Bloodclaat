#include <stdint.h>

static uint32_t turn(uint32_t x) { return x << 3 | x >> 29; }

uint32_t left_1_mix(uint32_t a, uint32_t b) { return turn(a) ^ b; }
