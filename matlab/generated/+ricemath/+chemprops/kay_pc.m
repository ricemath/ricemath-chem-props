function [out, err] = kay_pc(x, pc)
%KAY_PC Core function kay_pc of the C library; result in caller pressure units.
%   out = ricemath.chemprops.kay_pc(x, pc)
%
%   x: Real vector of caller values; empty vectors are allowed.
%   pc: Real vector of caller values; empty vectors are allowed.
%   out: result in caller pressure units; scalar, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('kay_pc', x, pc);
  else
    out = ricemath_chemprops_call('kay_pc', x, pc);
  end
end
