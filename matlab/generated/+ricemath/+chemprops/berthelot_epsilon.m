function [out, err] = berthelot_epsilon(eps_i, eps_j, k_ij)
%BERTHELOT_EPSILON Core function berthelot_epsilon of the C library; result in caller input units.
%   out = ricemath.chemprops.berthelot_epsilon(eps_i, eps_j, k_ij)
%
%   eps_i: Real array in caller units; broadcast against the other inputs.
%   eps_j: Real array in caller units; broadcast against the other inputs.
%   k_ij: Real array in caller units; broadcast against the other inputs.
%   out: result in caller input units; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('berthelot_epsilon', eps_i, eps_j, k_ij);
  else
    out = ricemath_chemprops_call('berthelot_epsilon', eps_i, eps_j, k_ij);
  end
end
