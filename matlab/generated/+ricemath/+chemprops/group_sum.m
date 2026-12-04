function out = group_sum(counts, values)
%GROUP_SUM Core function group_sum of the C library; result in caller contribution units.
%   out = ricemath.chemprops.group_sum(counts, values)
%
%   counts: Real vector of caller values; empty vectors are allowed.
%   values: Real vector of caller values; empty vectors are allowed.
%   out: result in caller contribution units; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('group_sum', counts, values);
end
