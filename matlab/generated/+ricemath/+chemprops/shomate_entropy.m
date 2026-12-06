function [out, err] = shomate_entropy(c, t)
%SHOMATE_ENTROPY Core function shomate_entropy of the C library; result in J/(mol K).
%   out = ricemath.chemprops.shomate_entropy(c, t)
%
%   c: Real vector of 8 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in J/(mol K); shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('shomate_entropy', c, t);
  else
    out = ricemath_chemprops_call('shomate_entropy', c, t);
  end
end
