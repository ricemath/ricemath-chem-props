function [out, err] = ambrose_walton_pressure(tc, pc, omega, t)
%AMBROSE_WALTON_PRESSURE Core function ambrose_walton_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.ambrose_walton_pressure(tc, pc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('ambrose_walton_pressure', tc, pc, omega, t);
  else
    out = ricemath_chemprops_call('ambrose_walton_pressure', tc, pc, omega, t);
  end
end
