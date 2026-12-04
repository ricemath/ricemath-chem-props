function out = cg_tm(sum)
%CG_TM Core function cg_tm of the C library; result in K.
%   out = ricemath.chemprops.cg_tm(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('cg_tm', sum);
end
