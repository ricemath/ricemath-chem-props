function [out, err] = joback_viscosity(mw, sums, t)
%JOBACK_VISCOSITY Core function joback_viscosity of the C library; result in Pa s.
%   out = ricemath.chemprops.joback_viscosity(mw, sums, t)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   sums: Real vector of 2 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa s; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('joback_viscosity', mw, sums, t);
  else
    out = ricemath_chemprops_call('joback_viscosity', mw, sums, t);
  end
end
