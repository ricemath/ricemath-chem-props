function out = joback_cp(sums, t)
%JOBACK_CP Core function joback_cp of the C library; result in J/(mol K).
%   out = ricemath.chemprops.joback_cp(sums, t)
%
%   sums: Real vector of 4 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in J/(mol K); shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_cp', sums, t);
end
