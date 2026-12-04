function out = rackett_volume(tc, pc, zra, t)
%RACKETT_VOLUME Core function rackett_volume of the C library; result in m^3/mol.
%   out = ricemath.chemprops.rackett_volume(tc, pc, zra, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   zra: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('rackett_volume', tc, pc, zra, t);
end
