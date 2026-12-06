function [out, err] = antoine_pressure(a, b, c, t)
%ANTOINE_PRESSURE Core function antoine_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.antoine_pressure(a, b, c, t)
%
%   a: Real array in caller units; broadcast against the other inputs.
%   b: Real array in caller units; broadcast against the other inputs.
%   c: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('antoine_pressure', a, b, c, t);
  else
    out = ricemath_chemprops_call('antoine_pressure', a, b, c, t);
  end
end
