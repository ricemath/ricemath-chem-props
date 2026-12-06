function [out, err] = joback_tm(sum)
%JOBACK_TM Core function joback_tm of the C library; result in K.
%   out = ricemath.chemprops.joback_tm(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in K; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('joback_tm', sum);
  else
    out = ricemath_chemprops_call('joback_tm', sum);
  end
end
