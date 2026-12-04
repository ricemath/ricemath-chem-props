function out = nasa9_h_rt(a, t)
%NASA9_H_RT Core function nasa9_h_rt of the C library; result dimensionless.
%   out = ricemath.chemprops.nasa9_h_rt(a, t)
%
%   a: Real vector of 9 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('nasa9_h_rt', a, t);
end
