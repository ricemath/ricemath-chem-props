function out = wagner36_pressure(coef, tc, pc, t)
%WAGNER36_PRESSURE Core function wagner36_pressure of the C library; result in Pa.
%   out = ricemath.chemprops.wagner36_pressure(coef, tc, pc, t)
%
%   coef: Real vector of 4 caller coefficients, the same for every element.
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('wagner36_pressure', coef, tc, pc, t);
end
