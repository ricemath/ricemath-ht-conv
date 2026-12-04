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
%! work = tempname();
%! mkdir(work);
%! cleanup = onCleanup(@() rmdir(work, 's'));
%! quote = @(s) ['''' strrep(s, '''', '''''') ''''];
%! expression = ['addpath(' quote(here) '); test_pkg(' quote(work) ',' quote(mex_file) ');'];
%! command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!            shell_quote(expression)];
%! [status, output] = system(command);
%! assert(status == 0, 'temporary package installation failed:\n%s', output);
%! assert(toc() < 60, 'package test exceeded one minute');
