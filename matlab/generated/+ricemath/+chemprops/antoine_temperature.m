function out = antoine_temperature(a, b, c, p)
%ANTOINE_TEMPERATURE Core function antoine_temperature of the C library; result in K.
%   out = ricemath.chemprops.antoine_temperature(a, b, c, p)
%
%   a: Real array in caller units; broadcast against the other inputs.
%   b: Real array in caller units; broadcast against the other inputs.
%   c: Real array in caller units; broadcast against the other inputs.
%   p: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('antoine_temperature', a, b, c, p);
end
