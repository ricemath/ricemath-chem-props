function out = joback_viscosity(mw, sums, t)
%JOBACK_VISCOSITY Core function joback_viscosity of the C library; result in Pa s.
%   out = ricemath.chemprops.joback_viscosity(mw, sums, t)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   sums: Real vector of 2 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa s; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_viscosity', mw, sums, t);
end
