function [out, err] = is_inchikey(key)
%IS_INCHIKEY Core function is_inchikey of the C library; char input; logical syntax result.
%   out = ricemath.chemprops.is_inchikey(key)
%
%   key: Real array in caller units; broadcast against the other inputs.
%   out: char input; logical syntax result; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('is_inchikey', key);
  else
    out = ricemath_chemprops_call('is_inchikey', key);
  end
end
