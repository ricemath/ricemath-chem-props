function out = lydersen_tc(tb, sum)
%LYDERSEN_TC Core function lydersen_tc of the C library; result in K.
%   out = ricemath.chemprops.lydersen_tc(tb, sum)
%
%   tb: Real array in caller units; broadcast against the other inputs.
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('lydersen_tc', tb, sum);
end
