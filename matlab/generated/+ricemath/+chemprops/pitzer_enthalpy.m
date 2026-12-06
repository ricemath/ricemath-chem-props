function [out, err] = pitzer_enthalpy(tc, omega, t)
%PITZER_ENTHALPY Core function pitzer_enthalpy of the C library; result in J/mol.
%   out = ricemath.chemprops.pitzer_enthalpy(tc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('pitzer_enthalpy', tc, omega, t);
  else
    out = ricemath_chemprops_call('pitzer_enthalpy', tc, omega, t);
  end
end
