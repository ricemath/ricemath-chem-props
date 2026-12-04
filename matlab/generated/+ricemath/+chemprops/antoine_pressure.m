function out = antoine_pressure(a, b, c, t)
%ANTOINE_PRESSURE Core function antoine_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.antoine_pressure(a, b, c, t)
%
%   a: Real array in caller units; broadcast against the other inputs.
%   b: Real array in caller units; broadcast against the other inputs.
%   c: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('antoine_pressure', a, b, c, t);
end
