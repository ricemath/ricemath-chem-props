function [out, err] = dippr_106_temperature(c, tc, y, t_lo, t_hi)
%DIPPR_106_TEMPERATURE Core function dippr_106_temperature of the C library; result in K.
%   out = ricemath.chemprops.dippr_106_temperature(c, tc, y, t_lo, t_hi)
%
%   c: Real vector of 5 caller coefficients, the same for every element.
%   tc: Real array in caller units; broadcast against the other inputs.
%   y: Real array in caller units; broadcast against the other inputs.
%   t_lo: Real array in caller units; broadcast against the other inputs.
%   t_hi: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('dippr_106_temperature', c, tc, y, t_lo, t_hi);
  else
    out = ricemath_chemprops_call('dippr_106_temperature', c, tc, y, t_lo, t_hi);
  end
end
