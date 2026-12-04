function out = cg_vc(sum)
%CG_VC Core function cg_vc of the C library; result in m^3/mol.
%   out = ricemath.chemprops.cg_vc(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   Errors: ricemath:chemprops:<kind name> with the C error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('cg_vc', sum);
end
