function out = joback_vc(sum)
%JOBACK_VC Core function joback_vc of the C library; result in m^3/mol.
%   out = ricemath.chemprops.joback_vc(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('joback_vc', sum);
end
