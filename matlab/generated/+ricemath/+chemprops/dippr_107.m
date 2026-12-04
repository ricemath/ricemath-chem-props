function out = dippr_107(c, t)
%DIPPR_107 Core function dippr_107 of the C library; result in caller coefficient units.
%   out = ricemath.chemprops.dippr_107(c, t)
%
%   c: Real vector of 5 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in caller coefficient units; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('dippr_107', c, t);
end
