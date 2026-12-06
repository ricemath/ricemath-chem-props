function [out, err] = rackett_volume_ref(tc, zra, t_ref, v_ref, t)
%RACKETT_VOLUME_REF Core function rackett_volume_ref of the C library; result in m^3/mol.
%   out = ricemath.chemprops.rackett_volume_ref(tc, zra, t_ref, v_ref, t)
%
%   tc: Real array in caller units; broadcast against the other inputs.
%   zra: Real array in caller units; broadcast against the other inputs.
%   t_ref: Real array in caller units; broadcast against the other inputs.
%   v_ref: Real array in caller units; broadcast against the other inputs.
%   t: Real array in caller units; broadcast against the other inputs.
%   out: result in m^3/mol; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('rackett_volume_ref', tc, zra, t_ref, v_ref, t);
  else
    out = ricemath_chemprops_call('rackett_volume_ref', tc, zra, t_ref, v_ref, t);
  end
end
