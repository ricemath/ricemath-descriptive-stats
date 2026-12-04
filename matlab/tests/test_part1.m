function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
    %
    %   Run with run_tests(); the expected values are the rows of the Rust replay file named by
    %   the environment variable RICEMATH_STATS_RESULTS (one Rust run of the C library).
    %
    % Outputs:
    %   none; the %!test blocks below are the tests.
    %
    % Errors:
    %   none.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function v = hexvals(text, cls)
%!  parts = strsplit(text, ',');
%!  v = zeros(1, numel(parts), cls);
%!  for k = 1:numel(parts)
%!    bytes = uint8(hex2dec(reshape(parts{k}, 2, []).'));
%!    v(k) = typecast(flipud(bytes), cls);
%!  end
%!end

%!function row = replay_row(number, ty, want_error)
%!  path = getenv('RICEMATH_STATS_RESULTS');
%!  assert(~isempty(path), 'RICEMATH_STATS_RESULTS is not set');
%!  lines = strsplit(fileread(path), "\n");
%!  row = {};
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) < 8 || ~strcmp(f{1}, 'R') || ~strcmp(f{2}, ty) || str2double(f{3}) ~= number
%!      continue
%!    end
%!    if (str2double(f{7}) ~= 0) == want_error
%!      row = f;
%!      return
%!    end
%!  end
%!  error('no replay row for function %d', number);
%!end

%!function r = run_row(number, ty, row)
%!  parts = strsplit(row{5}, ',');
%!  table = reshape(hexvals(strjoin(parts(1:4), ','), 'uint64'), 2, 2).';
%!  opts = num2cell(hexvals(strjoin(parts(5:end), ','), 'double'));
%!  if strcmp(ty, 'f32')
%!    table = single(table);
%!    opts = cellfun(@single, opts, 'UniformOutput', false);
%!  end
%!  switch number
%!    case 6
%!      r = ricemath.stats.fisher_exact(table, opts{:});
%!    case 7
%!      r = ricemath.stats.fisher_conditional_odds_ratio(table, opts{:});
%!    otherwise
%!      r = ricemath.stats.fisher_odds_ratio_interval(table, opts{:});
%!  end
%!end

%!function vals = as_values(r)
%!  if isstruct(r)
%!    vals = double(cell2mat(struct2cell(r)).');
%!  else
%!    vals = double(r);
%!  end
%!end

%!function check_bits(number)
%!  for ty = {'f64', 'f32'}
%!    row = replay_row(number, ty{1}, false);
%!    got = as_values(run_row(number, ty{1}, row));
%!    want = hexvals(row{6}, 'double');
%!    assert(isequaln(got, want));
%!    keep = ~isnan(want);
%!    assert(isequal(typecast(got(keep), 'uint64'), typecast(want(keep), 'uint64')));
%!  end
%!end

% Given one Rust run, when fisher_exact runs on its table, then the bits equal the replay row.
%!test
%! check_bits(6);

% Given one Rust run, when the conditional odds ratio runs, then the bits equal the replay row.
%!test
%! check_bits(7);

% Given one Rust run, when the odds ratio interval runs, then the bits equal the replay row.
%!test
%! check_bits(8);

% Given a single input, when a wrapper runs, then the result is single.
%!test
%! row = replay_row(6, 'f32', false);
%! assert(isa(run_row(6, 'f32', row).statistic, 'single'));

% Given an array option, when the wrapper runs, then the result keeps the shape and values.
%!test
%! row = replay_row(6, 'f64', false);
%! one = run_row(6, 'f64', row);
%! parts = strsplit(row{5}, ',');
%! table = reshape(hexvals(strjoin(parts(1:4), ','), 'uint64'), 2, 2).';
%! alt = hexvals(parts{5}, 'double');
%! r = ricemath.stats.fisher_exact(table, repmat(alt, 2, 3));
%! assert(size(r.statistic), [2 3]);
%! assert(all(r.p_value(:) == one.p_value));

% Given an input the Rust code rejects, when the wrapper runs, then the identifier is thrown.
%!test
%! row = replay_row(8, 'f64', true);
%! try
%!   run_row(8, 'f64', row);
%!   assert(false, 'no error was thrown');
%! catch err
%!   names = {'invalid_input', 'no_value'};
%!   kind = bitand(str2double(row{7}), 255);
%!   assert(err.identifier, ['ricemath:stats:' names{kind}]);
%! end

% Given a bad table, when the wrapper runs, then ricemath:stats:invalid_input is thrown.
%!error <not a 2 by 2|2 by 2> ricemath.stats.fisher_exact([1 2 3], 0)

% Given the crate manifest, when version runs, then the text equals the Cargo.toml version.
%!test
%! root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.stats.version(), tok{1});

% Given the generator list, when each name is looked up, then its wrapper file exists.
%!test
%! root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, text] = system(['python3 -I "' gen '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names) >= 4);
%! for k = 1:numel(names)
%!   file = fullfile(root, 'matlab', 'generated', '+ricemath', '+stats', [names{k} '.m']);
%!   assert(exist(file, 'file') == 2, names{k});
%! end
