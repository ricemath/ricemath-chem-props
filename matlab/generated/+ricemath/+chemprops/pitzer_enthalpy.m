function out = pitzer_enthalpy(tc, omega, t)
%PITZER_ENTHALPY Core function pitzer_enthalpy of the C library; result in J/mol.
%   out = ricemath.chemprops.pitzer_enthalpy(tc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('pitzer_enthalpy', tc, omega, t);
end
