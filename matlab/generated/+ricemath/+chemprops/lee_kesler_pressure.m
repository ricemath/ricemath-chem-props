function [out, err] = lee_kesler_pressure(tc, pc, omega, t)
%LEE_KESLER_PRESSURE Core function lee_kesler_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.lee_kesler_pressure(tc, pc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('lee_kesler_pressure', tc, pc, omega, t);
  else
    out = ricemath_chemprops_call('lee_kesler_pressure', tc, pc, omega, t);
  end
end
