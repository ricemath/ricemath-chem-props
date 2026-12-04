function out = joback_hfus(sum)
%JOBACK_HFUS Core function joback_hfus of the C library; result in J/mol.
%   out = ricemath.chemprops.joback_hfus(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_hfus', sum);
end
