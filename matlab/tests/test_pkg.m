function test_pkg()
    % TEST_PKG Build and install a package without changing the source tree.
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_pkg with run_tests');
end

%!function restore_package(saved_path, prefix, archprefix, listfile, work)
%!  pkg('prefix', prefix, archprefix);
%!  pkg('local_list', listfile);
%!  path(saved_path);
%!  if exist(work, 'dir')
%!    rmdir(work, 's');
%!  end
%!endfunction

%!test
%! tic();
%! saved_path = path();
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! mex_file = which('ricemath_htconv_mex');
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! work = tempname();
%! mkdir(work);
%! [prefix, archprefix] = pkg('prefix');
%! listfile = pkg('local_list');
%! cleanup = onCleanup(@() restore_package(saved_path, prefix, archprefix, listfile, work));
%! pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'packages'));
%! archive = build_pkg(fullfile(work, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(mex_file));
%! clear ricemath_htconv_call ricemath_htconv_mex;
%! pkg('load', 'ricemath-htconv');
%! assert(strncmp(which('ricemath_htconv_mex'), work, numel(work)));
%! assert(strncmp(which('ricemath_htconv_call'), work, numel(work)));
%! assert(strncmp(which('ricemath.htconv.colburn_nusselt'), work, numel(work)));
%! r = ricemath.htconv.colburn_nusselt(5e4, 3);
%! assert(isfinite(r.value) && r.value > 0 && r.out_of_range == 0);
%! pkg('unload', 'ricemath-htconv');
%! pkg('uninstall', '-local', 'ricemath-htconv');
%! [local, ~] = pkg('list');
%! assert(isempty(local));
%! assert(toc() < 60, 'package test exceeded one minute');
