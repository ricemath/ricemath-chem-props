function out = cg_omega(sum)
%CG_OMEGA Core function cg_omega of the C library; result in dimensionless.
%   out = ricemath.chemprops.cg_omega(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in dimensionless; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('cg_omega', sum);
end
