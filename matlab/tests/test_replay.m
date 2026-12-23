function test_replay()
    % TEST_REPLAY Replay every native R row through the public MATLAB wrappers.
    %   RICEMATH_CHEM_PROPS_RESULTS names the Rust fixture_results output.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_CHEM_PROPS_RESULTS');
    assert(~isempty(path), 'RICEMATH_CHEM_PROPS_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), char(10));
    [bound, layout] = ricemath_chemprops_mex('functions');
    % C declaration order, also the stable native function-number order.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_chemprops.h'));
    entries = regexp(header, 'int32_t rm_chemprops_(\w+)\(', 'tokens');
    names = cellfun(@(x) x{1}, entries, 'UniformOutput', false).';
    names = names(cellfun(@(x) isempty(regexp(x, '(_f32$|^error_kind)', 'once')), names));
    seen = zeros(2, numel(names));
    differences = {};
    count = numel(lines) - 1;
    for k = 1:count
        f = strsplit(lines{k}, char(9));
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'bad R line %d', k);
        n = str2double(f{3}) + 1;
        assert(n >= 1 && n <= numel(names) && n == fix(n), 'bad function on line %d', k);
        name = names{n};
        row = find(strcmp(bound, name));
        precision = 1 + strcmp(f{2}, 'f32');
        assert(any(strcmp(f{2}, {'f32', 'f64'})), 'bad type on line %d', k);
        seen(precision, n) = seen(precision, n) + 1;
        try
            args = replay_args(name, hex_values(f{5}), layout(row, :), precision);
            fn = str2func(['ricemath.chemprops.' name]);
            [r, err] = fn(args{:});
            check_row(r, err, f);
        catch ex
            differences{end + 1} = sprintf('line %d %s: %s', k, name, ex.message);
        end
    end
    ending = regexp(lines{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending) && str2double(ending{1}) == count, 'END count mismatch');
    % Expansion references cover the appended functions and both precisions.
    expansion_replay(root);
    seen(:, 61:74) = seen(:, 61:74) + 1;
    % is_inchikey has no fixture row; the explicit syntax tests below cover that binding.
    assert(all(all(seen(:, 2:end) > 0)), 'a bound function or precision has no fixture row');
    fprintf('MATLAB replay: %d rows (%d f64, %d f32), %d differences\n', ...
            count, sum(seen(1, :)), sum(seen(2, :)), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(isempty(differences), 'fixture replay has %d differences', numel(differences));
end

function expansion_replay(root)
    classes = {'double', 'single'};
    count = 0;
    for precision = 1:2
        for table = {'inverse', 'mixture'}
            inverse = strcmp(table{1}, 'inverse');
            text = fileread(fullfile(root, 'tests', 'data', [table{1} '.tsv']));
            rows = strsplit(strtrim(text), char(10));
            for k = 1:numel(rows)
                if rows{k}(1) == '#'
                    continue
                end
                f = strsplit(rows{k}, char(9));
                name = f{1};
                convert = @(x) cast(x, classes{precision});
                if inverse
                    p = sscanf(f{2}, '%f').';
                    n = 5;
                    if strncmp(name, 'wagner', 6) || ~isempty(regexp(name, '10[25]_', 'once'))
                        n = 4;
                    end
                    args = [{convert(p(1:n))}, num2cell(convert(p(n + 1:end))), ...
                            num2cell(convert(cellfun(@str2double, f(4:6))))];
                    want = str2double(f{3});
                    tolerance = 1e-8;
                    if precision == 2
                        tolerance = 1e-5;
                    end
                else
                    if strncmp(name, 'kay_', 4)
                        args = {convert(sscanf(f{2}, '%f').'), convert(sscanf(f{3}, '%f').')};
                    else
                        args = {convert(str2double(f{2})), convert(str2double(f{3}))};
                        if ~strcmp(f{4}, '-')
                            args{3} = convert(str2double(f{4}));
                        end
                    end
                    want = str2double(f{5});
                    tolerance = 4 * double(eps(classes{precision}));
                end
                fn = str2func(['ricemath.chemprops.' name]);
                got = fn(args{:});
                assert(abs(double(got) - want) <= tolerance * max(abs(want), 1e-300), ...
                       'expansion reference differs: %s', name);
                bad = args;
                bad{1}(1) = NaN;
                [out, err] = fn(bad{:});
                assert(isempty(out) && strcmp(err.kind, 'invalid_input'));
                count = count + 1;
            end
        end
    end
    assert(count == 134, 'expansion reference row count');
end

function values = hex_values(text)
    if strcmp(text, '-')
        values = [];
        return
    end
    words = strsplit(text, ',');
    assert(all(cellfun(@numel, words) == 16), 'a value must have 16 hex digits');
    values = hex2num(char(words)).';
end

function args = replay_args(name, values, layout, precision)
    classes = {'double', 'single'};
    if strcmp(name, 'parse_record') || strcmp(name, 'is_inchikey')
        args = {char(values)};
        return
    end
    if strcmp(name, 'record_eval')
        assert(numel(values) == 14);
        r = struct('present', values(1), 'form', values(2), 'count', values(3), ...
                   'tmin', values(4), 'tmax', values(5), 'coefficients', values(6:13));
        args = {r, cast(values(14), classes{precision})};
        return
    end
    sizes = max(layout(2:layout(1) + 1), 1);
    if strcmp(name, 'group_sum')
        sizes = [values(1), numel(values) - values(1) - 1];
        values = values(2:end);
    end
    args = cell(1, numel(sizes));
    pos = 1;
    for k = 1:numel(sizes)
        args{k} = cast(values(pos:pos + sizes(k) - 1), classes{precision});
        pos = pos + sizes(k);
    end
    assert(pos == numel(values) + 1, 'argument count differs from layout');
end

function check_row(r, err, f)
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        assert(isempty(r), 'a failure returned a result');
        assert(err.code == status && err.set == 0, 'unexpected C detail code or presence bits');
        if ~isempty(err.field)
            field = err.field;
        end
    elseif isstruct(r)
        r = [r.present, r.form, double(r.count), r.tmin, r.tmax, r.coefficients];
    end
    assert(status == str2double(f{7}), 'status differs: got %d, want %s', status, f{7});
    assert(strcmp(field, f{8}), 'detail field differs: got %s, want %s', field, f{8});
    expected = hex_values(f{6});
    assert(isequal(typecast(double(r(:)), 'uint64'), typecast(expected(:), 'uint64')), ...
           'result bits differ');
end

%!test
%! % Given the native results, when every R line is replayed, then bits and details match.
%! test_replay ();

%!test
%! % Given no results variable, when replay starts, then the failure names the variable.
%! saved = getenv ('RICEMATH_CHEM_PROPS_RESULTS');
%! unwind_protect
%!   unsetenv ('RICEMATH_CHEM_PROPS_RESULTS');
%!   fail ('test_replay ()', 'RICEMATH_CHEM_PROPS_RESULTS');
%! unwind_protect_cleanup
%!   setenv ('RICEMATH_CHEM_PROPS_RESULTS', saved);
%! end_unwind_protect

%!test
%! % Given syntax checks without fixture rows, when called, then both output forms work.
%! [r, err] = ricemath.chemprops.is_inchikey ('AAAAAAAAAAAAAA-BBBBBBBBBB-N');
%! assert (r);
%! assert (isempty (err));
%! assert (! ricemath.chemprops.is_inchikey ('invalid'));
%! [r, err] = ricemath.chemprops.parse_record ('');
%! assert (r.present, 0);
%! assert (isempty (err));
%! [r, err] = ricemath.chemprops.record_eval (r, 300);
%! assert (isempty (r));
%! assert (err.field, 'record');
