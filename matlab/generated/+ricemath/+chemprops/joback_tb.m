function out = joback_tb(sum)
%JOBACK_TB Core function joback_tb of the C library; result in K.
%   out = ricemath.chemprops.joback_tb(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_tb', sum);
end
