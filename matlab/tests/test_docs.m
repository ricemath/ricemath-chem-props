function test_docs(document)
    % TEST_DOCS Check the documented script, output lines and complete API index.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    example = regexp(document, '```matlab\n(.*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, script), example)), ...
           'documented MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker '\s*```text\n(.*?)```'], ...
                      'tokens', 'once');
    assert(~isempty(expected), 'missing documented output block');
    actual = evalc(script);
    want = strsplit(expected{1}, sprintf('\n'), 'CollapseDelimiters', false);
    got = strsplit(actual, sprintf('\n'), 'CollapseDelimiters', false);
    assert(numel(got) == numel(want), 'example output line count differs');
    for k = 1:numel(want)
        assert(strcmp(got{k}, want{k}), ...
               'example output line %d differs: got "%s", want "%s"', k, got{k}, want{k});
    end
    pairs = regexp(document, '```matlab\n([^`]*)```\s*<!-- output -->\s*```text\n([^`]*)```', ...
                   'tokens');
    assert(numel(pairs) >= 50, 'too few page examples with output');
    for k = 1:numel(pairs)
        got = evalc(pairs{k}{1});
        assert(strcmp(got, pairs{k}{2}), ...
               'page example %d differs: got "%s", want "%s"', k, got, pairs{k}{2});
    end
    previous = pwd;
    restore = onCleanup(@() cd(previous));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'could not list binding functions');
    names = strsplit(strtrim(names), sprintf('\n'));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['`ricemath.chemprops.' names{k} '('])), ...
               'document omits function %s', names{k});
    end
end

%!test
%! % Given the document, when the example runs, then script, output and API index agree.
%! test_docs ();

%!test
%! % Given an edited output line, when checked, then the failure names that line.
%! root = fileparts (fileparts (fileparts (which ('test_docs'))));
%! doc = fileread (fullfile (root, 'docs', 'matlab.md'));
%! changed = regexprep (doc, '(<!-- expected output[^>]*-->\s*```text\n)[^\n]*', '$1changed');
%! assert (! strcmp (changed, doc));
%! fail ('test_docs (changed)', 'example output line 1 differs');
