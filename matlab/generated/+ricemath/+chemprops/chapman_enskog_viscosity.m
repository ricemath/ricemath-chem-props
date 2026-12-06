function [out, err] = chapman_enskog_viscosity(mw, sigma, eps_k, t)
%CHAPMAN_ENSKOG_VISCOSITY Core function chapman_enskog_viscosity of the C library; result in Pa s.
%   out = ricemath.chemprops.chapman_enskog_viscosity(mw, sigma, eps_k, t)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   sigma: Real array in caller units; broadcast against the other inputs.
%   eps_k: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa s; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('chapman_enskog_viscosity', mw, sigma, eps_k, t);
  else
    out = ricemath_chemprops_call('chapman_enskog_viscosity', mw, sigma, eps_k, t);
  end
end
