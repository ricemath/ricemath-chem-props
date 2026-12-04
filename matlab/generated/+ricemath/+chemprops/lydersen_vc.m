function out = lydersen_vc(sum)
%LYDERSEN_VC Core function lydersen_vc of the C library; result in m^3/mol.
%   out = ricemath.chemprops.lydersen_vc(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('lydersen_vc', sum);
end
