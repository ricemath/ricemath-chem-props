function out = chapman_enskog_viscosity(mw, sigma, eps_k, t)
%CHAPMAN_ENSKOG_VISCOSITY Core function chapman_enskog_viscosity of the C library; result in Pa s.
%   out = ricemath.chemprops.chapman_enskog_viscosity(mw, sigma, eps_k, t)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   sigma: Real array in caller units; broadcast against the other inputs.
%   eps_k: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa s; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('chapman_enskog_viscosity', mw, sigma, eps_k, t);
end
