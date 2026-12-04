function out = lydersen_pc(mw, sum)
%LYDERSEN_PC Core function lydersen_pc of the C library; result in Pa.
%   out = ricemath.chemprops.lydersen_pc(mw, sum)
%
%   mw: Real array in caller units; broadcast against the other inputs.
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in Pa; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('lydersen_pc', mw, sum);
end
