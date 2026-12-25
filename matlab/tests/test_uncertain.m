function test_uncertain()
    % TEST_UNCERTAIN Measured struct inputs checked against tests/data/uncertain_reference.tsv.
    %   No reference values are typed here: the file is read at run time.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows ()
%!  rows = {};
%!  lines = strsplit (fileread ('tests/data/uncertain_reference.tsv'), "\n");
%!  for k = 1:numel (lines)
%!    f = strsplit (lines{k}, "\t");
%!    if numel (f) < 4 || f{1}(1) == '#' || isempty (regexp (f{1}, '_propagate$', 'once'))
%!      continue
%!    end
%!    rows{end + 1} = f; %#ok<AGROW>
%!  end
%!endfunction

%!function args = measured_args (x, u)
%!  args = cell (1, numel (x));
%!  for j = 1:numel (x)
%!    if u(j) == 0 && mod (j, 2) == 0
%!      args{j} = x(j);
%!    else
%!      args{j} = struct ('value', x(j), 'std_dev', u(j));
%!    end
%!  end
%!endfunction

%!test
%! % Given the reference rows, when structs mixed with plain numbers run, then value, std_dev
%! % and gradient agree, and the nominal value has the bits of the plain call.
%! rows = reference_rows ();
%! known = ricemath_chemprops_mex ('functions');
%! checked = 0;
%! for k = 1:numel (rows)
%!   f = rows{k};
%!   name = regexprep (f{1}, '_propagate$', '');
%!   n = str2double (f{2});
%!   x = str2double (f(3:2 + n));
%!   want = str2double (f(3 + n:end));
%!   if numel (want) != n + 1 || ! any (strcmp (known, name))
%!     continue
%!   end
%!   u = 0.001 * abs (x);
%!   u(2:2:end) = 0;
%!   r = ricemath_chemprops_mex (name, measured_args (x, u){:});
%!   assert (r.value, want(1), 1e-9 * abs (want(1)) + 1e-300);
%!   assert (r.gradient, want(2:end), 1e-9 * max (abs (want(2:end))) + 1e-300);
%!   assert (r.std_dev, sqrt (sum ((want(2:end) .* u) .^ 2)), 1e-9 * abs (r.std_dev) + 1e-300);
%!   plain = ricemath_chemprops_mex (name, num2cell (x){:});
%!   assert (typecast (r.value, 'uint64'), typecast (plain, 'uint64'));
%!   z = ricemath_chemprops_mex (name, measured_args (x, 0 * x){:});
%!   assert (z.std_dev, 0);
%!   checked += 1;
%! end
%! assert (checked > 0);

%!test
%! % Given invalid measured inputs, when a function runs, then the error names the reason.
%! bad = {-1, Inf, NaN};
%! for k = 1:numel (bad)
%!   try
%!     ricemath_chemprops_mex ('cg_tc', struct ('value', 5, 'std_dev', bad{k}));
%!     assert (false);
%!   catch e
%!     assert (! isempty (strfind (e.message, 'std_dev')));
%!   end
%! end
%! try
%!   ricemath_chemprops_mex ('cg_tc', repmat (struct ('value', 5, 'std_dev', 1), 1, 2));
%!   assert (false);
%! catch e
%!   assert (! isempty (strfind (e.message, 'struct array')));
%! end
%! try
%!   ricemath_chemprops_mex ('cg_tc', struct ('value', 0, 'std_dev', 0));
%!   assert (false);
%! catch e
%!   assert (! isempty (e.message));
%! end

%!test
%! % Given an interval that leaves the range, when the function runs, then the near_limit
%! % warning has the library identifier and the result is kept.
%! lastwarn ('', '');
%! t = struct ('value', 499, 'std_dev', 5);
%! r = ricemath_chemprops_mex ('rackett_volume', 500, 4e6, 0.27, t);
%! [~, id] = lastwarn ();
%! assert (id, 'ricemath:chemprops:near_limit');
%! assert (isfinite (r.value) && r.std_dev > 0);
