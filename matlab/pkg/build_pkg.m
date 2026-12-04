function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build a local Octave archive using an already compiled MEX file.
    %   ARCHIVE = BUILD_PKG(OUT_DIR, MEX_FILE) stages files below OUT_DIR.
    %   OUT_DIR must be outside this checkout. No compilation or publication occurs.
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fileparts(fileparts(here)));
    out_dir = resolved_path(out_dir);
    if strcmp(out_dir, root) || strncmp(out_dir, [root filesep], numel(root) + 1)
        error('build_pkg:source_tree', 'out_dir must be outside the source tree');
    end
    if ~exist(mex_file, 'file')
        error('build_pkg:no_mex', 'mex_file must name a compiled MEX file');
    end
    description = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\r\n]+)', 'tokens', 'once');
    name = ['ricemath-htconv-' version{1}];
    [ok, message] = mkdir(out_dir);
    assert(ok, message);
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_htconv_mex.' mexext()]));
    copyfile(fullfile(here, 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools', 'matlab', 'gen_mex.py')) ...
               ' --list'];
    [status, output] = system(command);
    assert(status == 0, 'build_pkg:functions', 'cannot list generated functions');
    names = strsplit(strtrim(output), char(10));
    index = sprintf('ricemath-htconv >> Single-phase convection correlations\nConvection\n');
    for k = 1:numel(names)
        index = [index sprintf('  ricemath.htconv.%s\n', names{k})];
    end
    index = [index sprintf('  ricemath.htconv.version\n')];
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'cannot create INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, '%s', index);
    clear close_file;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function result = resolved_path(value)
    % Resolve existing ancestors too, so a symlink cannot stage into the checkout.
    value = make_absolute_filename(value);
    result = canonicalize_file_name(value);
    if isempty(result)
        [parent, leaf, ext] = fileparts(value);
        parent = resolved_path(parent);
        name = [leaf ext];
        if strcmp(name, '..')
            result = fileparts(parent);
        elseif strcmp(name, '.')
            result = parent;
        else
            result = fullfile(parent, name);
        end
    end
end

function quoted = shell_quote(value)
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
