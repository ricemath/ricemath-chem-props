function out = lee_kesler_acentric(tc, pc, tb)
%LEE_KESLER_ACENTRIC Core function lee_kesler_acentric of the C library; result dimensionless.
%   out = ricemath.chemprops.lee_kesler_acentric(tc, pc, tb)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   tb: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('lee_kesler_acentric', tc, pc, tb);
end
