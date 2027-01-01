function test_shapes()
    % TEST_SHAPES Slice wrappers checked against the Rust core and invalid shapes.
    %   Expected bits come from one Rust fixture_results run, supplied by the gate through
    %   RICEMATH_CHEM_PROPS_RESULTS. No reference values are typed here.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function v = from_hex (hex)
%!  bytes = uint8 (hex2dec (reshape (hex, 2, []).'));
%!  v = typecast (fliplr (bytes(:).'), 'double');
%!endfunction

%!test
%! % Given every named wrapper, when called with Rust inputs, then its bits match Rust.
%! ids = [10:17, 27:28, 32:40, 48:49];
%! wanted = {'dippr_100', 'dippr_101', 'dippr_102', 'dippr_104', 'dippr_105', ...
%!           'dippr_106', 'dippr_107', 'group_sum', 'joback_cp', 'joback_viscosity', ...
%!           'nasa7_cp_r', 'nasa7_h_rt', 'nasa7_s_r', 'nasa9_cp_r', 'nasa9_h_rt', ...
%!           'nasa9_s_r', 'shomate_cp', 'shomate_enthalpy', 'shomate_entropy', ...
%!           'wagner_pressure', 'wagner36_pressure'};
%! [names, layout] = ricemath_chemprops_mex ('functions');
%! lines = strsplit (fileread (getenv ('RICEMATH_CHEM_PROPS_RESULTS')), "\n");
%! seen = zeros (2, numel (ids));
%! for k = 1:numel (lines)
%!   f = strsplit (lines{k}, "\t");
%!   if numel (f) < 8 || ! strcmp (f{1}, 'R') || str2double (f{7}) != 0
%!     continue
%!   end
%!   at = find (ids == str2double (f{3}));
%!   if isempty (at)
%!     continue
%!   end
%!   name = wanted{at};
%!   row = find (strcmp (names, name));
%!   assert (! isempty (row));
%!   vals = cellfun (@from_hex, strsplit (f{5}, ','));
%!   sizes = layout(row, 2:layout(row, 1) + 1);
%!   if strcmp (name, 'group_sum')
%!     sizes = [vals(1), numel(vals) - vals(1) - 1];
%!     vals = vals(2:end);
%!   end
%!   args = cell (1, numel (sizes));
%!   pos = 1;
%!   for j = 1:numel (sizes)
%!     n = sizes(j);
%!     if ! strcmp (name, 'group_sum')
%!       n = max (n, 1);
%!     end
%!     args{j} = vals(pos:pos + n - 1);
%!     pos = pos + n;
%!   end
%!   precision = 1 + strcmp (f{2}, 'f32');
%!   if precision == 2
%!     args = cellfun (@single, args, 'UniformOutput', false);
%!   end
%!   fn = str2func (['ricemath.chemprops.' name]);
%!   got = fn (args{:});
%!   expected = from_hex (f{6});
%!   if precision == 2
%!     assert (class (got), 'single');
%!     assert (typecast (got, 'uint32'), typecast (single (expected), 'uint32'));
%!   else
%!     assert (typecast (got, 'uint64'), typecast (expected, 'uint64'));
%!   end
%!   seen(precision, at) = seen(precision, at) + 1;
%!   if ! strcmp (name, 'group_sum')
%!     bad = args;
%!     j = find (sizes > 0, 1);
%!     bad{j} = bad{j}(1:end - 1);
%!     id = '';
%!     try
%!       fn (bad{:});
%!     catch err
%!       id = err.identifier;
%!     end
%!     assert (id, 'ricemath:chemprops:bad_argument');
%!   end
%! end
%! assert (all (seen(:) > 0));

%!test
%! % Given slices, when empty or large vectors are passed, then no flat limit applies.
%! assert (ricemath.chemprops.group_sum ([], []), 0);
%! assert (ricemath.chemprops.group_sum (single ([]), []), single (0));
%! assert (ricemath.chemprops.group_sum (ones (1, 1000), ones (1000, 1)), 1000);
%! assert (ricemath.chemprops.group_sum ([1 2], single ([3; 4])), single (11));
%! id = '';
%! try
%!   ricemath.chemprops.group_sum ([1 2], 3);
%! catch err
%!   id = err.identifier;
%! end
%! assert (id, 'ricemath:chemprops:invalid_input');

%!test
%! % Given coefficients, when a matrix or sparse vector is passed, then it is refused safely.
%! for value = {ones(2, 2), sparse(ones(1, 4))}
%!   id = '';
%!   try
%!     ricemath.chemprops.dippr_102 (value{1}, 300);
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert (id, 'ricemath:chemprops:bad_argument');
%! end

%!test
%! % Given fixed coefficients, when temperatures broadcast, then the output keeps shape.
%! out = ricemath.chemprops.dippr_100 ([1 0 0 0 0], single (ones (2, 3)));
%! assert (out, single (ones (2, 3)));
%! assert (size (ricemath.chemprops.dippr_100 ([1; 0; 0; 0; 0], zeros (0, 3))), [0 3]);

%!test
%! % Given C number forms, when skipped bindings are listed, then only deferred forms appear.
%! [status, text] = system ('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert (status, 0);
%! header = fileread ('capi/include/ricemath_chemprops.h');
%! entries = regexp (header, 'int32_t rm_chemprops_(\w+)\(', 'tokens');
%! bound = ricemath_chemprops_mex ('functions');
%! expected = '';
%! for k = 1:numel (entries)
%!   name = entries{k}{1};
%!   plain = regexprep (name, '_(ratio|i64)$', '');
%!   if ! strcmp (name, plain) && any (strcmp (bound, plain))
%!     expected = [expected name ': the forms of this language come with its own task' char(10)];
%!   end
%! end
%! assert (! isempty (expected));
%! assert (text, expected);

%!test
%! % Given slice inputs, when a matrix is passed, then both precisions reject its shape.
%! for convert = {@double, @single}
%!   for args = {{ones(2, 2), ones(1, 4)}, {ones(1, 4), ones(2, 2)}}
%!     values = cellfun (convert{1}, args{1}, 'UniformOutput', false);
%!     id = '';
%!     try
%!       ricemath.chemprops.group_sum (values{:});
%!     catch err
%!       id = err.identifier;
%!     end
%!     assert (id, 'ricemath:chemprops:bad_argument');
%!   end
%! end
