function test_ratio()
    % TEST_RATIO Replay tests/data/ratio.tsv for the three ratio-of-means functions.
    %   The limits agree within 1e-9 of the largest of the limits and the ratio.
    %   A limit that does not exist must be NaN and kind must name the shape.
    %   The data file is read in place.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'ratio.tsv')), "\n");
    lines = lines(~cellfun(@isempty, lines) & ~strncmp(lines, '#', 1));
    kinds = {'bounded', 'outside', 'at_most', 'at_least', 'unlimited'};
    count = 0;
    for k = 1:numel(lines)
        f = strsplit(lines{k}, "\t");
        v = double(strcmp(f{4}, 'welch'));
        conf = str2double(f{5});
        a = str2double(strsplit(f{2}, ','));
        b = str2double(strsplit(f{3}, ','));
        switch f{1}
            case 'ratio_of_means_from_summary'
                r = ricemath.stats.ratio_of_means_from_summary( ...
                    a(1), a(2), a(3), b(1), b(2), b(3), v, conf);
            case 'ratio_of_means_paired'
                r = ricemath.stats.ratio_of_means_paired(a, b, conf);
            otherwise
                r = ricemath.stats.ratio_of_means(a, b, v, conf);
        end
        want_kind = find(strcmp(kinds, f{6})) - 1;
        assert(r.kind == want_kind, 'kind differs in row %d', k);
        want_ratio = str2double(f{7});
        assert(abs(r.ratio - want_ratio) <= 1e-12 * abs(want_ratio), ...
               'ratio differs in row %d', k);
        got = [r.lower r.upper r.up_to r.from];
        if strcmp(f{6}, 'bounded')
            present = 1:2;
        elseif strcmp(f{6}, 'outside')
            present = 3:4;
        else
            present = [];
        end
        absent = setdiff(1:4, present);
        assert(all(isnan(got(absent))), 'an absent limit is a number in row %d', k);
        if ~isempty(present)
            want = [str2double(f{10}) str2double(f{11})];
            scale = max([abs(want) abs(r.ratio)]);
            assert(all(abs(got(present) - want) <= 1e-9 * scale), 'limits differ in row %d', k);
        end
        count = count + 1;
    end
    assert(count > 30, 'too few rows');
end
