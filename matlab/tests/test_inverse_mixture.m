function test_inverse_mixture()
    % TEST_INVERSE_MIXTURE Replay generated expansion references and reject invalid inputs.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    count = 0;
    for group = {'inverse', 'mixture'}
        lines = strsplit(fileread(fullfile(root, 'tests', 'data', [group{1} '.tsv'])), '\n');
        for k = 1:numel(lines)
            if isempty(lines{k}) || lines{k}(1) == '#'
                continue
            end
            f = strsplit(lines{k}, '\t');
            name = f{1};
            if strcmp(group{1}, 'inverse')
                p = sscanf(f{2}, '%f')';
                n = 5;
                if strncmp(name, 'wagner', 6) || strncmp(name, 'dippr_102', 9) || ...
                        strncmp(name, 'dippr_105', 9)
                    n = 4;
                end
                args = [{p(1:n)}, num2cell(p(n + 1:end)), num2cell(cellfun(@str2double, f(4:6)))];
                want = str2double(f{3});
                tol = 1e-8 * want;
                bad = args;
                bad{end - 1} = 0;
            else
                [args, want, tol, bad] = mixture_args(name, f);
            end
            fun = str2func(['ricemath.chemprops.' name]);
            got = fun(args{:});
            assert(abs(got - want) <= tol);
            [~, err] = fun(bad{:});
            assert(~isempty(err));
            count = count + 1;
        end
    end
    assert(count == 67);
end

function [args, want, tol, bad] = mixture_args(name, f)
    % MIXTURE_ARGS Read the input and expected result of one mixture reference row.
    if strncmp(name, 'kay', 3)
        args = {sscanf(f{2}, '%f')', sscanf(f{3}, '%f')'};
    else
        args = {str2double(f{2}), str2double(f{3})};
        if ~strcmp(f{4}, '-')
            args{3} = str2double(f{4});
        end
    end
    want = str2double(f{5});
    tol = 4 * eps * max(abs(want), 1e-300);
    bad = args;
    if strncmp(name, 'kay', 3)
        bad{1} = [];
    else
        bad{1} = -1;
    end
end

%!test
%! % Given references, when the wrappers run, then values and invalid-input errors agree.
%! test_inverse_mixture();
