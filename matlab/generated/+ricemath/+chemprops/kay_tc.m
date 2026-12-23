function [out, err] = kay_tc(x, tc)
%KAY_TC Core function kay_tc of the C library; result in the units of `tc`.
%   out = ricemath.chemprops.kay_tc(x, tc)
%
%   x: Real vector of caller values; empty vectors are allowed.
%   tc: Real vector of caller values; empty vectors are allowed.
%   out: result in the units of `tc`; scalar, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('kay_tc', x, tc);
  else
    out = ricemath_chemprops_call('kay_tc', x, tc);
  end
end
