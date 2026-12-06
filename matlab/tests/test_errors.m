function test_errors()
    % TEST_ERRORS Both public error forms preserve the C status and detail.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, when two outputs are requested, then the detail is returned.
%! [r, err] = ricemath.chemprops.antoine_pressure (1, 2, 3, -4);
%! assert (isempty (r));
%! assert (err.status, 1025);
%! assert (err.kind_name, 'invalid_input');
%! assert (err.field, 't');
%! assert (err.reason, 't + c must be greater than 0');
%! assert (err.message, ['invalid input t: ' err.reason]);
%! assert (err.code, err.status);
%! assert (err.set, 0);
%! assert (! isfield (err, 'expected'));
%! assert (! isfield (err, 'found'));
%! assert (! isfield (err, 'index'));
%! assert (! isfield (err, 'expected_value'));
%! assert (! isfield (err, 'found_value'));
%! caught = false;
%! try
%!   ricemath.chemprops.antoine_pressure (1, 2, 3, -4);
%! catch ex
%!   caught = true;
%!   assert (ex.identifier, 'ricemath:chemprops:invalid_input');
%!   assert (ex.message, err.message);
%! end
%! assert (caught);

%!test
%! % Given overflow, when either error form is used, then NoValue retains its reason.
%! [r, err] = ricemath.chemprops.antoine_pressure (1000, 0, 0, 1);
%! assert (isempty (r));
%! assert (err.status, 2);
%! assert (err.kind_name, 'no_value');
%! assert (err.field, '');
%! assert (err.message, ['no value: ' err.reason]);
%! assert (! isempty (err.reason));
%! caught = false;
%! try
%!   ricemath.chemprops.antoine_pressure (1000, 0, 0, 1);
%! catch ex
%!   caught = true;
%!   assert (ex.identifier, 'ricemath:chemprops:no_value');
%!   assert (ex.message, err.message);
%! end
%! assert (caught);

%!test
%! % Given a successful call, when two outputs are used, then err is empty.
%! [r, err] = ricemath.chemprops.group_sum (single ([1 2]), [3 4]);
%! assert (r, single (11));
%! assert (isempty (err));
%! [version, err] = ricemath.chemprops.version ();
%! assert (ischar (version) && ! isempty (version));
%! assert (isempty (err));
%! [r, err] = ricemath.chemprops.group_sum ([1 2], 3);
%! assert (isempty (r));
%! assert (err.field, 'values');
%! assert (err.status, 769);

%!test
%! % Given a broadcast failure, when two outputs are used, then no partial result escapes.
%! [r, err] = ricemath.chemprops.antoine_pressure (1, 2, 3, single ([1 -4 2]));
%! assert (isempty (r));
%! assert (err.status, 1025);
%! assert (err.field, 't');
