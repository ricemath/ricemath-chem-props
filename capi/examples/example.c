#include "ricemath_chemprops.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    /* Invented inputs, not property data for any fluid. */
    const double coefficients[5] = {2.0, 0.5, 0.0, 0.0, 0.0};
    double value = 0.0;
    float value_f32 = 0.0F;
    RmChempropsErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_chemprops_antoine_pressure(4.5, 1500.0, -60.0, 400.0,
                                    &value, &detail) != RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("antoine_pressure = %.15g\n", value);
    if (rm_chemprops_dippr_100(coefficients, 300.0, &value, &detail)
        != RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("dippr_100 = %.15g\n", value);
    if (rm_chemprops_rackett_volume(600.0, 4000000.0, 0.27, 300.0,
                                  &value, &detail) != RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("rackett_volume = %.15g\n", value);
    if (rm_chemprops_joback_tb_f32(100.0F, &value_f32, &detail)
        != RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("joback_tb_f32 = %.6g\n", (double)value_f32);
    if (rm_chemprops_eucken_conductivity(30.0, 20.0, 0.00001,
                                       &value, &detail) != RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("eucken_conductivity = %.15g\n", value);
    code = rm_chemprops_rackett_volume(600.0, 4000000.0, 0.27, -1.0,
                                     &value, &detail);
    if (code == RM_CHEMPROPS_OK) {
        return EXIT_FAILURE;
    }
    printf("error code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
           " field=%s reason=%s\n", code, rm_chemprops_error_kind(code),
           rm_chemprops_error_kind_name(code), code / 256 - 1,
           detail.field, detail.reason);
    return EXIT_SUCCESS;
}
