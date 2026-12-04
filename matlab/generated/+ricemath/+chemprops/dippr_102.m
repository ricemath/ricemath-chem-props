function out = dippr_102(c, t)
%DIPPR_102 Core function dippr_102 of the C library; result in caller coefficient units.
%   out = ricemath.chemprops.dippr_102(c, t)
%
%   c: Real vector of 4 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in caller coefficient units; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('dippr_102', c, t);
end
