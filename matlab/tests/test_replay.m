function test_replay()
    % TEST_REPLAY Octave replay of the fixture results of the Rust core.
    %   Run by run_tests.m. Reads the file named by RICEMATH_PLATES_SHELLS_RESULTS
    %   (lines R and END of wasm/examples/fixture_results.rs) and calls the public wrappers.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function names = bound_names()
%!  names = {'circular_uniform', 'annular_uniform', 'annular_inner_load', 'circular_point', ...
%!           'circular_patch', 'cylinder_edge', 'spherical_dome_weight', 'spherical_dome_snow', ...
%!           'conical_roof_weight', 'levy_simply_supported', 'levy_clamped', 'sphere_pressure', ...
%!           'cylinder_pressure', 'cone_pressure', 'ellipsoid_pressure', 'torus_pressure', ...
%!           'navier_uniform', 'navier_patch', 'navier_point'};
%!endfunction

%!function widths = bound_widths()
%! % Argument widths in the flat list, in the order of the C header (P plate, E/T/s one).
%!  widths = {[3 1 1 1 1], [3 1 1 1 1 1], [3 1 1 1 1 1], [3 1 1 1 1], [3 1 1 1 1 1], ...
%!            [3 1 2 1], [1 1 1], [1 1 1], [1 1 1], [3 2 1 2 1], [3 2 1 2 1], [1 1], [1 1], ...
%!            [1 1 1], [1 1 1 1], [1 1 1 1], [3 2 1 2 1], [3 2 1 4 2 1], [3 2 1 2 2 1]};
%!endfunction

%!function args = split_args(flat, widths)
%!  args = cell(1, numel(widths));
%!  at = 0;
%!  for k = 1:numel(widths)
%!    args{k} = flat(at + (1:widths(k)));
%!    at = at + widths(k);
%!  end
%!endfunction

%!function values = to_doubles(hexes)
%!  values = hex2num(char(hexes))';
%!endfunction

%!function text = bits_of(values)
%!  text = '-';
%!  if ! isempty(values)
%!    text = strjoin(cellstr(num2hex(double(values(:))))', ',');
%!  end
%!endfunction

%!test
%! path = getenv('RICEMATH_PLATES_SHELLS_RESULTS');
%! assert(! isempty(path), 'RICEMATH_PLATES_SHELLS_RESULTS is not set');
%! assert(exist(path, 'file'), 2, ['RICEMATH_PLATES_SHELLS_RESULTS names no file: ' path]);
%! text = fileread(path);
%! rows = regexp(text, '^R\t(f32|f64)\t(\d+)\t[^\t]*\t([^\t]*)\t([^\t]*)\t(\d+)\t([^\t\n]*)$', ...
%!               'tokens', 'lineanchors');
%! ended = regexp(text, '^END (\d+)$', 'tokens', 'lineanchors');
%! assert(numel(ended), 1, 'one END line is needed');
%! assert(numel(strfind(text, sprintf('\nR\t'))) + (text(1) == 'R'), numel(rows), 'R column count');
%! names = bound_names();
%! widths = bound_widths();
%! total = cellfun(@(r) numel(r{3}), rows);
%! joined = strjoin(cellfun(@(r) r{3}, rows, 'UniformOutput', false), ',');
%! all_values = hex2num(char(strsplit(joined, ',')))';
%! seen = false(2, numel(names));
%! diffs = {};
%! tic();
%! at = 0;
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   single_in = row{1}(2) == '3';
%!   id = str2double(row{2}) + 1;
%!   n = (total(k) + 1) / 17;
%!   flat = all_values(at + (1:n));
%!   at = at + n;
%!   if single_in
%!     flat = single(flat);
%!   end
%!   args = split_args(flat, widths{id});
%!   [r, err] = ricemath_platesshells_call(names{id}, args{:});
%!   got_status = 0;
%!   got_field = '-';
%!   got_bits = '-';
%!   if isempty(err)
%!     parts = struct2cell(r);
%!     values = [];
%!     for j = 1:numel(parts)
%!       values = [values, double(parts{j}(:))'];
%!     end
%!     got_bits = bits_of(values);
%!   else
%!     got_status = err.status;
%!     if isfield(err, 'field')
%!       got_field = err.field;
%!     end
%!   end
%!   same = got_status == str2double(row{5}) && strcmp(got_field, row{6});
%!   if ! same || ! strcmp(got_bits, row{4})
%!     diffs{end + 1} = sprintf('line %d, %s: status %d/%s, field %s/%s, bits %s/%s', k, ...
%!                              names{id}, got_status, row{5}, got_field, row{6}, got_bits, row{4});
%!   end
%!   seen(1 + single_in, id) = true;
%! end
%! printf('replayed %d lines, %d differences, %.1f s\n', numel(rows), numel(diffs), toc());
%! for k = 1:min(10, numel(diffs))
%!   printf('%s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);
%! assert(numel(rows), str2double(ended{1}{1}), 'the count differs from END');
%! assert(all(seen(:)), 'a bound function has no line');
