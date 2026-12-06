function [out, err] = version()
%VERSION Version of the Rust crate behind the C library.
%   out = ricemath.chemprops.version()
%
%   out: char row vector; err is empty (the version helper cannot return a C status).
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, err] = ricemath_chemprops_call('version');
end
