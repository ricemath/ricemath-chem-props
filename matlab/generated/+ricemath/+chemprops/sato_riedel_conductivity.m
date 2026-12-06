function [out, err] = sato_riedel_conductivity(tc, tb, mw, t)
%SATO_RIEDEL_CONDUCTIVITY Core function sato_riedel_conductivity of the C library; result in W/(m K).
%   out = ricemath.chemprops.sato_riedel_conductivity(tc, tb, mw, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   tb: Real array in caller units; broadcast against the other inputs.
%   mw: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in W/(m K); shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('sato_riedel_conductivity', tc, tb, mw, t);
  else
    out = ricemath_chemprops_call('sato_riedel_conductivity', tc, tb, mw, t);
  end
end
