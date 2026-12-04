function out = joback_tm(sum)
%JOBACK_TM Core function joback_tm of the C library; result in K.
%   out = ricemath.chemprops.joback_tm(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_tm', sum);
end
