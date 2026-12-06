function [out, err] = costald_volume(tc, v_star, omega, t)
%COSTALD_VOLUME Core function costald_volume of the C library; result in m^3/mol.
%   out = ricemath.chemprops.costald_volume(tc, v_star, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   v_star: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('costald_volume', tc, v_star, omega, t);
  else
    out = ricemath_chemprops_call('costald_volume', tc, v_star, omega, t);
  end
end
