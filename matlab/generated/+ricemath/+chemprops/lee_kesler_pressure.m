function out = lee_kesler_pressure(tc, pc, omega, t)
%LEE_KESLER_PRESSURE Core function lee_kesler_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.lee_kesler_pressure(tc, pc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('lee_kesler_pressure', tc, pc, omega, t);
end
