function [out, err] = riedel_enthalpy(tc, pc, tb)
%RIEDEL_ENTHALPY Core function riedel_enthalpy of the C library; result in J/mol.
%   out = ricemath.chemprops.riedel_enthalpy(tc, pc, tb)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   tb: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('riedel_enthalpy', tc, pc, tb);
  else
    out = ricemath_chemprops_call('riedel_enthalpy', tc, pc, tb);
  end
end
