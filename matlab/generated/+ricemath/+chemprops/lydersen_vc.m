function [out, err] = lydersen_vc(sum)
%LYDERSEN_VC Core function lydersen_vc of the C library; result in m^3/mol.
%   out = ricemath.chemprops.lydersen_vc(sum)
%
%   sum: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('lydersen_vc', sum);
  else
    out = ricemath_chemprops_call('lydersen_vc', sum);
  end
end
