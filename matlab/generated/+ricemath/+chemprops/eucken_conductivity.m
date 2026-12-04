function out = eucken_conductivity(mw, cv, eta)
%EUCKEN_CONDUCTIVITY Core function eucken_conductivity of the C library; result in W/(m K).
%   out = ricemath.chemprops.eucken_conductivity(mw, cv, eta)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   cv: Real array in caller units; broadcast against the other inputs.
%   eta: Real array in caller units; broadcast against the other inputs.
%   out: result in W/(m K); shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('eucken_conductivity', mw, cv, eta);
end
