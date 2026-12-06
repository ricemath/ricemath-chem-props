function [out, err] = cg_omega(sum)
%CG_OMEGA Core function cg_omega of the C library; result in dimensionless.
%   out = ricemath.chemprops.cg_omega(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in dimensionless; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('cg_omega', sum);
  else
    out = ricemath_chemprops_call('cg_omega', sum);
  end
end
