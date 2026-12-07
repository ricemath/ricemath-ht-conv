function test_pkg(work, mex_file)
    % TEST_PKG Isolate the package registry in a child Octave process.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        disp('run through test_pkg with run_tests');
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    pkg('local_list', fullfile(work, 'packages'));
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('install', '-local', archive);
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-htconv'));
    pkg('load', 'ricemath-htconv');
    assert(strncmp(which('ricemath_htconv_mex'), work, numel(work)));
    assert(strncmp(which('ricemath_htconv_call'), work, numel(work)));
    assert(strncmp(which('ricemath.htconv.colburn_nusselt'), work, numel(work)));
    r = ricemath.htconv.colburn_nusselt(5e4, 3);
    assert(isfinite(r.value) && r.value > 0 && r.out_of_range == 0);
    pkg('unload', 'ricemath-htconv');
    clear cleanup;
    [local, ~] = pkg('list');
    assert(isempty(local));
end

%!function quoted = shell_quote(value)
%!  quoted = ['''' strrep(value, '''', '''"''"''') ''''];
%!endfunction

%!test
%! tic();
%! here = fileparts(which('test_pkg'));
%! mex_file = which('ricemath_htconv_mex');
%! % Package staging must stay outside the checkout even with a local TMPDIR.
%! work = tempname(fullfile(filesep(), 'tmp'));
%! mkdir(work);
%! cleanup = onCleanup(@() rmdir(work, 's'));
%! quote = @(s) ['''' strrep(s, '''', '''''') ''''];
%! expression = ['addpath(' quote(here) '); test_pkg(' quote(work) ',' quote(mex_file) ');'];
%! command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!            shell_quote(expression)];
%! [status, output] = system(command);
%! assert(status == 0, 'temporary package installation failed:\n%s', output);
%! assert(toc() < 60, 'package test exceeded one minute');

%!test
%! saved_path = path();
%! cleanup = onCleanup(@() path(saved_path));
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! cargo = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
%! assert(~isempty(strfind(description, ['Version: ' version{1}])));
%! copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
%!                    'Copyright[^\r\n]+', 'match', 'once');
%! assert(~isempty(strfind(description, ['Author: ' copyright])));
%! assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
%! caught = false;
%! try
%!   build_pkg(fullfile(root, 'matlab', 'must_not_be_created'), which('ricemath_htconv_mex'));
%! catch err
%!   caught = strcmp(err.identifier, 'build_pkg:source_tree');
%! end
%! assert(caught, 'builder must reject output inside the checkout');
%! assert(~exist(fullfile(root, 'matlab', 'must_not_be_created'), 'dir'));
