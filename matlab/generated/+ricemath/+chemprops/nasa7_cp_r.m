function out = nasa7_cp_r(a, t)
%NASA7_CP_R Core function nasa7_cp_r of the C library; result dimensionless.
%   out = ricemath.chemprops.nasa7_cp_r(a, t)
%
%   a: Real vector of 7 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('nasa7_cp_r', a, t);
end
