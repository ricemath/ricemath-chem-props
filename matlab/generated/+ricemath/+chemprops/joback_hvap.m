function [out, err] = joback_hvap(sum)
%JOBACK_HVAP Core function joback_hvap of the C library; result in J/mol.
%   out = ricemath.chemprops.joback_hvap(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in J/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('joback_hvap', sum);
  else
    out = ricemath_chemprops_call('joback_hvap', sum);
  end
end
