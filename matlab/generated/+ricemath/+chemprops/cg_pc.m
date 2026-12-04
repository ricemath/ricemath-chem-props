function out = cg_pc(sum)
%CG_PC Core function cg_pc of the C library; result in Pa.
%   out = ricemath.chemprops.cg_pc(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('cg_pc', sum);
end
