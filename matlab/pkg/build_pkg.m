function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build a local Octave binary package without writing into the checkout.
    %   archive = build_pkg(out_dir, mex_file)
    %   Supply an existing MEX gateway built for the target Octave and platform.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    mex_file = canonicalize_file_name(mex_file);
    assert(~isempty(mex_file) && isfile(mex_file), 'MEX file does not exist');
    scratch = canonicalize_file_name(tempdir());
    assert(allowed_output(out_dir, root, scratch), ...
           'package output must be outside the checkout');
    ancestor = out_dir;
    while ~isfolder(ancestor)
        ancestor = fileparts(ancestor);
    end
    resolved = canonicalize_file_name(ancestor);
    assert(allowed_output(resolved, root, scratch), ...
           'package output must be outside the checkout');
    if ~isfolder(out_dir)
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    name = ['ricemath-chemprops-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'gateway'));
    copyfile(fullfile(root, 'matlab', 'src', 'ricemath_chemprops_call.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(mex_file, fullfile(inst, ['ricemath_chemprops_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    previous = pwd;
    restore = onCleanup(@() cd(previous));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'could not list binding functions');
    functions = strsplit(strtrim(names), sprintf('\n'));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'could not write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-chemprops >> Chemical property correlations\nCorrelations\n');
    for k = 1:numel(functions)
        fprintf(index, '  ricemath.chemprops.%s\n', functions{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function ok = allowed_output(path, root, scratch)
    % ALLOWED_OUTPUT Accept paths outside the checkout or inside a run-local temporary folder.
    inside = @(p, base) strcmp(p, base) || strncmp(p, [base filesep], numel(base) + 1);
    ok = ~inside(path, root);
    if ~ok && ~isempty(scratch) && ~strcmp(scratch, root) && inside(scratch, root)
        sources = {'matlab', 'src', 'capi', 'tools', 'tests'};
        relative = scratch(numel(root) + 2:end);
        first = strtok(relative, filesep);
        ok = inside(path, scratch) && ~any(strcmp(first, sources));
    end
end
