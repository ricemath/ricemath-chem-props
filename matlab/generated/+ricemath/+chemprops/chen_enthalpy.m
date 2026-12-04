function out = chen_enthalpy(tc, pc, tb)
%CHEN_ENTHALPY Core function chen_enthalpy of the C library; result in J/mol.
%   out = ricemath.chemprops.chen_enthalpy(tc, pc, tb)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   tb: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('chen_enthalpy', tc, pc, tb);
end
