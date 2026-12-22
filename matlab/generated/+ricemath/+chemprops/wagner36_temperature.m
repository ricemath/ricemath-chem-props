function [out, err] = wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)
%WAGNER36_TEMPERATURE Core function wagner36_temperature of the C library; result in K.
%   out = ricemath.chemprops.wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)
%
%   coef: Real vector of 4 caller coefficients, the same for every element.
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   p: Real array in caller units; broadcast against the other inputs.
%   t_lo: Real array in caller units; broadcast against the other inputs.
%   t_hi: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('wagner36_temperature', coef, tc, pc, p, t_lo, t_hi);
  else
    out = ricemath_chemprops_call('wagner36_temperature', coef, tc, pc, p, t_lo, t_hi);
  end
end
