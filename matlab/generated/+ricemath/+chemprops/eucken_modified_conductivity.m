function [out, err] = eucken_modified_conductivity(mw, cv, eta)
%EUCKEN_MODIFIED_CONDUCTIVITY Core function eucken_modified_conductivity of the C library; result in W/(m K).
%   out = ricemath.chemprops.eucken_modified_conductivity(mw, cv, eta)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   cv: Real array in caller units; broadcast against the other inputs.
%   eta: Real array in caller units; broadcast against the other inputs.
%   out: result in W/(m K); shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('eucken_modified_conductivity', mw, cv, eta);
  else
    out = ricemath_chemprops_call('eucken_modified_conductivity', mw, cv, eta);
  end
end
