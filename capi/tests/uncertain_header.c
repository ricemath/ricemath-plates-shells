/* The two headers in one program, in C and in C++. */
#include "second_measured.h"
#include "ricemath_platesshells_uncertain.h"
#include "second_measured.h"
int main(void) {
    rm_measured m = {1.0, 0.0};
    rm_measured_out_f32 o = {0.0f, 0.0f, 0};
    return (int)(m.value - 1.0) + (int)o.note;
}
