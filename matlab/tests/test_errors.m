function test_errors()
    % TEST_ERRORS Both public error forms preserve the C status and detail.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, when either form is used, then its details agree.
%! inputs = {[1 2 3 -4], [1000 0 0 1]};
%! statuses = [1025 2];
%! kinds = {'invalid_input', 'no_value'};
%! fields = {'t', ''};
%! prefixes = {'invalid input t: ', 'no value: '};
%! reasons = {'t + c must be greater than 0', 'the result is not a finite value of the type'};
%! for k = 1:numel (inputs)
%!   args = num2cell (inputs{k});
%!   [r, err] = ricemath.chemprops.antoine_pressure (args{:});
%!   assert (isempty (r));
%!   expected = struct ('status', statuses(k), 'kind_name', kinds{k}, ...
%!                      'message', [prefixes{k} reasons{k}], 'code', statuses(k), ...
%!                      'set', 0, 'field', fields{k}, 'reason', reasons{k});
%!   assert (err, expected);
%!   caught = false;
%!   try
%!     ricemath.chemprops.antoine_pressure (args{:});
%!   catch ex
%!     caught = true;
%!     assert (ex.identifier, ['ricemath:chemprops:' err.kind_name]);
%!     assert (ex.message, err.message);
%!   end
%!   assert (caught);
%! end

%!test
%! % Given success or slice mismatch, when two outputs are used, then err reflects status.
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
