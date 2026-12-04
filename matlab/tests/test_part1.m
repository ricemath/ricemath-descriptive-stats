function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
    %
    % The expected values are the rows of one Rust run of the C library: the TSV file named by
    % the environment variable RICEMATH_STATS_RESULTS (the fixture_results example).
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function v = hexvals(text, cls)
%!  parts = strsplit(text, ',');
%!  v = zeros(1, numel(parts), cls);
%!  for k = 1:numel(parts)
%!    v(k) = typecast(flipud(uint8(hex2dec(reshape(parts{k}, 2, []).'))), cls);
%!  end
%!end

%!function [r, row, table, parts] = run_row(number, ty, want_error)
%!  lines = strsplit(fileread(getenv('RICEMATH_STATS_RESULTS')), "\n");
%!  for k = 1:numel(lines)
%!    row = strsplit(lines{k}, "\t");
%!    if numel(row) >= 8 && strcmp(row{1}, 'R') && strcmp(row{2}, ty) ...
%!       && str2double(row{3}) == number && (str2double(row{7}) ~= 0) == want_error
%!      break
%!    end
%!  end
%!  parts = strsplit(row{5}, ',');
%!  table = reshape(hexvals(strjoin(parts(1:4), ','), 'uint64'), 2, 2).';
%!  opts = num2cell(hexvals(strjoin(parts(5:end), ','), 'double'));
%!  names = {'', '', '', '', '', 'fisher_exact', 'fisher_conditional_odds_ratio', ...
%!           'fisher_odds_ratio_interval'};
%!  if strcmp(ty, 'f32')
%!    table = single(table);
%!    opts = cellfun(@single, opts, 'UniformOutput', false);
%!  end
%!  r = ricemath.stats.(names{number})(table, opts{:});
%!end

%!function check_bits(number)
%!  for ty = {'f64', 'f32'}
%!    [r, row] = run_row(number, ty{1}, false);
%!    if isstruct(r)
%!      got = double(cell2mat(struct2cell(r)).');
%!    else
%!      got = double(r);
%!    end
%!    want = hexvals(row{6}, 'double');
%!    keep = ~isnan(want);
%!    assert(isequal(isnan(got), isnan(want)));
%!    assert(isequal(typecast(got(keep), 'uint64'), typecast(want(keep), 'uint64')));
%!  end
%!end

% Given one Rust run, when a wrapper of the Fisher module runs, then the bits equal the row.
%!test
%! check_bits(6);
%! check_bits(7);
%! check_bits(8);

% Given a single input, when a wrapper runs, then the result is single.
%!test
%! assert(isa(run_row(6, 'f32', false).statistic, 'single'));

% Given an array option, when the wrapper runs, then the result keeps the shape and values.
%!test
%! [one, ~, table, parts] = run_row(6, 'f64', false);
%! r = ricemath.stats.fisher_exact(table, repmat(hexvals(parts{5}, 'double'), 2, 3));
%! assert(size(r.statistic), [2 3]);
%! assert(all(r.p_value(:) == one.p_value));

% Given an input the Rust code rejects, when the wrapper runs, then the identifier is thrown.
%!error <2 by 2> ricemath.stats.fisher_exact([1 2 3], 0)
%!test
%! try
%!   run_row(8, 'f64', true);
%!   assert(false, 'no error was thrown');
%! catch err
%!   assert(strncmp(err.identifier, 'ricemath:stats:', 15), err.identifier);
%! end

% Given the crate manifest, when version runs, then the text equals the Cargo.toml version.
%!test
%! root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.stats.version(), tok{1});

% Given the generator list, when each name is looked up, then its wrapper file exists.
%!test
%! root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
%! [status, text] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! for k = 1:numel(names)
%!   file = fullfile(root, 'matlab', 'generated', '+ricemath', '+stats', [names{k} '.m']);
%!   assert(exist(file, 'file') == 2, names{k});
%! end
