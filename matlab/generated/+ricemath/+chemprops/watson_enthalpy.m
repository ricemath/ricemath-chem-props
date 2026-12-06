function [out, err] = watson_enthalpy(tc, t_ref, h_ref, n, t)
%WATSON_ENTHALPY Core function watson_enthalpy of the C library; result in the unit of `h_ref`.
%   out = ricemath.chemprops.watson_enthalpy(tc, t_ref, h_ref, n, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   t_ref: Real array in caller units; broadcast against the other inputs.
%   h_ref: Real array in caller units; broadcast against the other inputs.
%   n: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in the unit of `h_ref`; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('watson_enthalpy', tc, t_ref, h_ref, n, t);
  else
    out = ricemath_chemprops_call('watson_enthalpy', tc, t_ref, h_ref, n, t);
  end
end
