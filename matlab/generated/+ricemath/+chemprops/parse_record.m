function [out, err] = parse_record(line)
%PARSE_RECORD Core function parse_record of the C library; UTF-8 char input; numeric record struct result.
%   out = ricemath.chemprops.parse_record(line)
%
%   line: Real array in caller units; broadcast against the other inputs.
%   out: UTF-8 char input; numeric record struct result; shape of the inputs, single if an input is single.
%   [out, err] returns C failures as a detail struct; err is empty on success.
%   One output throws ricemath:chemprops:<kind name> with the Rust error text.
%
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_chemprops_call('parse_record', line);
  else
    out = ricemath_chemprops_call('parse_record', line);
  end
end
