function [out, err] = joback_pc(atoms, sum)
%JOBACK_PC Core function joback_pc of the C library; result in Pa.
%   out = ricemath.chemprops.joback_pc(atoms, sum)
%
%   atoms: Real array in caller units; broadcast against the other inputs.
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('joback_pc', atoms, sum);
  else
    out = ricemath_chemprops_call('joback_pc', atoms, sum);
  end
end
