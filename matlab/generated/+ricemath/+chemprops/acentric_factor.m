function [out, err] = acentric_factor(pc, psat)
%ACENTRIC_FACTOR Core function acentric_factor of the C library; result dimensionless.
%   out = ricemath.chemprops.acentric_factor(pc, psat)
%
%   pc: Real array in caller units; broadcast against the other inputs.
%   psat: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('acentric_factor', pc, psat);
  else
    out = ricemath_chemprops_call('acentric_factor', pc, psat);
  end
end
