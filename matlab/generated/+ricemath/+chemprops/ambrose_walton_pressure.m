function out = ambrose_walton_pressure(tc, pc, omega, t)
%AMBROSE_WALTON_PRESSURE Core function ambrose_walton_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.ambrose_walton_pressure(tc, pc, omega, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('ambrose_walton_pressure', tc, pc, omega, t);
end
