function [out, err] = shomate_enthalpy(c, t)
%SHOMATE_ENTHALPY Core function shomate_enthalpy of the C library; result in kJ/mol.
%   out = ricemath.chemprops.shomate_enthalpy(c, t)
%
%   c: Real vector of 8 caller coefficients, the same for every element.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in kJ/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('shomate_enthalpy', c, t);
  else
    out = ricemath_chemprops_call('shomate_enthalpy', c, t);
  end
end
