function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-platesshells-<version>.tar.gz.
    %   tarball = build_pkg(out_dir, mex_file)
    %
    % Inputs:
    %   out_dir: folder for the staging folder and the tarball (created if absent; never in the
    %   tree).
    %   mex_file: path of the compiled MEX file ricemath_platesshells_mex.
    %
    % Outputs:
    %   tarball: full path of the written tar.gz file.
    %
    % Errors: an error if mex_file is missing or out_dir is inside the source tree.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    if ~exist(mex_file, 'file')
        error('build_pkg:no_mex', 'MEX file not found: %s', mex_file);
    end
    out_dir = absolute_name(out_dir);
    if strncmp([out_dir filesep], [root filesep], numel(root) + 1)
        error('build_pkg:in_tree', 'out_dir must be outside the source tree');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    text = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = ['ricemath-platesshells-' version];
    stage = fullfile(out_dir, 'stage');
    top = fullfile(stage, 'ricemath-platesshells');
    inst = fullfile(top, 'inst');
    mkdir(inst);
    copy_all(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), top);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'COPYING'));
    copy_all(fullfile(root, 'LICENSE-*'), top);
    write_index(fullfile(top, 'INDEX'), root);
    tarball = fullfile(out_dir, [name '.tar.gz']);
    tar_name = fullfile(out_dir, [name '.tar']);
    tar(tar_name, 'ricemath-platesshells', stage);
    gzip(tar_name, out_dir);
    delete(tar_name);
    confirm_recursive_rmdir(false, 'local');
    rmdir(stage, 's');
end

function copy_all(pattern, dest)
    files = dir(pattern);
    for k = 1:numel(files)
        copyfile(fullfile(files(k).folder, files(k).name), dest);
    end
end

function path = absolute_name(path)
    path = make_absolute_filename(path);
    if exist(path, 'dir')
        path = canonicalize_file_name(path);
    else
        [parent, name, ext] = fileparts(path);
        path = fullfile(absolute_name(parent), [name ext]);
    end
end

function write_index(file, root)
    script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, out] = system(['python3 -I "' script '" --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed');
    end
    names = strsplit(strtrim(out), "\n");
    fid = fopen(file, 'w');
    fprintf(fid, 'ricemath-platesshells >> Plates and shells\nricemath.platesshells\n');
    fprintf(fid, '  %s\n', names{:});
    fclose(fid);
end
