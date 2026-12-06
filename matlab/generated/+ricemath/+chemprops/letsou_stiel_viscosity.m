function [out, err] = letsou_stiel_viscosity(tc, pc, omega, mw, t)
%LETSOU_STIEL_VISCOSITY Core function letsou_stiel_viscosity of the C library; result in Pa s.
%   out = ricemath.chemprops.letsou_stiel_viscosity(tc, pc, omega, mw, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   omega: Real array in caller units; broadcast against the other inputs.
%   mw: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa s; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('letsou_stiel_viscosity', tc, pc, omega, mw, t);
  else
    out = ricemath_chemprops_call('letsou_stiel_viscosity', tc, pc, omega, mw, t);
  end
end
