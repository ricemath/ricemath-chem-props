function out = version()
%VERSION Version of the Rust crate behind the C library.
%   out = ricemath.chemprops.version()
%
%   out: char row vector.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_chemprops_call('version');
end
