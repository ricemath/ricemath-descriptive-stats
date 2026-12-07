function test_pkg(folder, archive)
    % TEST_PKG  Install in a fresh Octave process with only temporary package state.
    %   No caller package settings or installed packages are changed.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin > 0
        pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
        pkg('local_list', fullfile(folder, 'packages'));
        pkg('install', '-local', archive);
        uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-descriptive-stats'));
        pkg('load', 'ricemath-descriptive-stats');
        assert(strncmp(which('ricemath_descriptive_stats_mex'), folder, numel(folder)));
        assert(strncmp(which('ricemath.stats.mean'), folder, numel(folder)));
        assert(isa(ricemath.stats.mean([1 2 3]), 'double'));
        version = regexp(archive, 'ricemath-descriptive-stats-(.+)\.tar\.gz$', 'tokens', 'once');
        assert(ricemath.stats.version(), version{1});
        pkg('unload', 'ricemath-descriptive-stats');
        clear ricemath_descriptive_stats_mex ricemath_descriptive_stats_call;
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    absolute_paths = cellfun(@make_absolute_filename, strsplit(saved_path, pathsep()), ...
                             'UniformOutput', false);
    path(strjoin(absolute_paths, pathsep()));
    addpath(fullfile(root, 'matlab', 'pkg'));
    folder = tempname();
    mkdir(folder);
    clean_folder = onCleanup(@() rmdir(folder, 's'));
    archive = build_pkg(folder, which('ricemath_descriptive_stats_mex'));
    entries = dir(folder);
    assert(numel(entries) == 3, 'staging directory was not removed');
    inspect = fullfile(folder, 'inspect');
    untar(archive, inspect);
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
    package = fullfile(inspect, ['ricemath-descriptive-stats-', crate_version{1}]);
    for name = {'DESCRIPTION', 'LICENSE-MIT', 'LICENSE-APACHE', 'COPYING', 'INDEX'}
        assert(isfile(fullfile(package, name{1})), ['missing ', name{1}]);
    end
    index = fileread(fullfile(package, 'INDEX'));
    assert(~isempty(strfind(index, 'ricemath.stats.mean')));
    assert(fileread(fullfile(package, 'LICENSE-MIT')), fileread('LICENSE-MIT'));
    assert(fileread(fullfile(package, 'LICENSE-APACHE')), fileread('LICENSE-APACHE'));
    code = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                   strrep(fullfile(root, 'matlab', 'tests'), '''', ''''''), ...
                   strrep(folder, '''', ''''''), strrep(archive, '''', ''''''));
    quoted = ['''', strrep(code, '''', '''"''"'''), ''''];
    [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ', ...
                               quoted]);
    assert(status == 0, output);
end

%!test
%! test_pkg();

%!test
%! % Given a checkout output path, building must reject it before creating files.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! saved_path = path();
%! restore_path = onCleanup(@() path(saved_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! destination = fullfile(root, 'matlab', 'pkg', 'must_not_exist');
%! try
%!   build_pkg(destination, which('ricemath_descriptive_stats_mex'));
%!   error('test:missing', 'checkout output path was accepted');
%! catch err
%!   assert(err.identifier, 'build_pkg:directory');
%! end
%! assert(~isfolder(destination));
