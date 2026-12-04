function out = joback_hf(sum)
%JOBACK_HF Core function joback_hf of the C library; result in J/mol.
%   out = ricemath.chemprops.joback_hf(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_hf', sum);
end
