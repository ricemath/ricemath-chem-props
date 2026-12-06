function [out, err] = joback_cp(sums, t)
%JOBACK_CP Core function joback_cp of the C library; result in J/(mol K).
%   out = ricemath.chemprops.joback_cp(sums, t)
%
%   sums: Real vector of 4 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in J/(mol K); shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('joback_cp', sums, t);
  else
    out = ricemath_chemprops_call('joback_cp', sums, t);
  end
end
