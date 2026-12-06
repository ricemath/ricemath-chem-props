function [out, err] = lee_kesler_acentric(tc, pc, tb)
%LEE_KESLER_ACENTRIC Core function lee_kesler_acentric of the C library; result dimensionless.
%   out = ricemath.chemprops.lee_kesler_acentric(tc, pc, tb)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   pc: Real array in caller units; broadcast against the other inputs.
%   tb: Real array in caller units; broadcast against the other inputs.
%   out: result dimensionless; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('lee_kesler_acentric', tc, pc, tb);
  else
    out = ricemath_chemprops_call('lee_kesler_acentric', tc, pc, tb);
  end
end
