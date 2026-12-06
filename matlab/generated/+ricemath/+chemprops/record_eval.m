function [out, err] = record_eval(record, t)
%RECORD_EVAL Core function record_eval of the C library; numeric record struct and scalar temperature; real result.
%   out = ricemath.chemprops.record_eval(record, t)
%
%   record: scalar numeric record struct returned by parse_record.
%   t: real scalar temperature in K; single selects the f32 export.
%   out: numeric record struct and scalar temperature; real result.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('record_eval', record, t);
  else
    out = ricemath_chemprops_call('record_eval', record, t);
  end
end
