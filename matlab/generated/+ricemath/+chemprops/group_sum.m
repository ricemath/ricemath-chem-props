function [out, err] = group_sum(counts, values)
%GROUP_SUM Core function group_sum of the C library; result in caller contribution units.
%   out = ricemath.chemprops.group_sum(counts, values)
%
%   counts: Real vector of caller values; empty vectors are allowed.
%   values: Real vector of caller values; empty vectors are allowed.
%   out: result in caller contribution units; scalar, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('group_sum', counts, values);
  else
    out = ricemath_chemprops_call('group_sum', counts, values);
  end
end
