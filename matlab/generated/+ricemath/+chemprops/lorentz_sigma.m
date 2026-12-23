function [out, err] = lorentz_sigma(sigma_i, sigma_j)
%LORENTZ_SIGMA Core function lorentz_sigma of the C library; result in caller input units.
%   out = ricemath.chemprops.lorentz_sigma(sigma_i, sigma_j)
%
%   sigma_i: Real array in caller units; broadcast against the other inputs.
%   sigma_j: Real array in caller units; broadcast against the other inputs.
%   out: result in caller input units; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('lorentz_sigma', sigma_i, sigma_j);
  else
    out = ricemath_chemprops_call('lorentz_sigma', sigma_i, sigma_j);
  end
end
