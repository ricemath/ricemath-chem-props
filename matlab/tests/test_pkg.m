function test_pkg(isolated)
    % TEST_PKG Build and load the package with an isolated prefix and package database.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folders = {fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
                   fileparts(which('ricemath_chemprops_mex')), fileparts(mfilename('fullpath'))};
        code = '';
        for k = 1:numel(folders)
            quote = char(39);
            code = [code 'addpath(' quote strrep(folders{k}, quote, [quote quote]) quote ');'];
        end
        code = [code 'test_pkg(true);'];
        quoted = [quote strrep(code, quote, [quote char(34) quote char(34) quote]) quote];
        status = system(['octave --no-gui --no-window-system --norc --quiet --eval ' quoted]);
        assert(status == 0, 'isolated package test failed');
        return
    end
    assert(isolated);
    original_path = path;
    restore_path = onCleanup(@() path(original_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    work = tempname();
    mkdir(work);
    remove_work = onCleanup(@() rmdir(work, 's'));
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'packages'));
    mex_file = which('ricemath_chemprops_mex');
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(isfile(archive), 'package archive missing');
    pkg('install', '-local', archive);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-chemprops'));
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_chemprops_mex;
    pkg('load', 'ricemath-chemprops');
    gateway = which('ricemath_chemprops_mex');
    wrapper = which('ricemath.chemprops.dippr_100');
    assert(strncmp(gateway, work, numel(work)), 'gateway did not load from temporary package');
    assert(strncmp(wrapper, work, numel(work)), 'wrapper did not load from temporary package');
    assert(ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300), 152);
    assert(ricemath.chemprops.version(), '0.1.0');
end

%!test
%! % Given a compiled gateway, when installed locally, then the isolated package is usable.
%! test_pkg ();
