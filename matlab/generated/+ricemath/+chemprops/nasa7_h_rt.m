function [out, err] = nasa7_h_rt(a, t)
%NASA7_H_RT Core function nasa7_h_rt of the C library; result dimensionless.
%   out = ricemath.chemprops.nasa7_h_rt(a, t)
%
%   a: Real vector of 7 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('nasa7_h_rt', a, t);
  else
    out = ricemath_chemprops_call('nasa7_h_rt', a, t);
  end
end
