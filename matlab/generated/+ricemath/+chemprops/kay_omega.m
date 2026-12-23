function [out, err] = kay_omega(x, omega)
%KAY_OMEGA Core function kay_omega of the C library; result in the units of `omega`.
%   out = ricemath.chemprops.kay_omega(x, omega)
%
%   x: Real vector of caller values; empty vectors are allowed.
%   omega: Real vector of caller values; empty vectors are allowed.
%   out: result in the units of `omega`; scalar, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('kay_omega', x, omega);
  else
    out = ricemath_chemprops_call('kay_omega', x, omega);
  end
end
