function out = joback_tc(tb, sum)
%JOBACK_TC Core function joback_tc of the C library; result in K.
%   out = ricemath.chemprops.joback_tc(tb, sum)
%
%   tb: Real array in caller units; broadcast against the other inputs.
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_tc', tb, sum);
end
