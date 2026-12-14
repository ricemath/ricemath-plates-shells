function test_replay()
%TEST_REPLAY Octave replay of the fixture results of the Rust core.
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
%!  values = zeros(1, numel(hexes));
%!  for k = 1:numel(hexes)
%!    values(k) = hex2num(hexes{k});
%!  end
%!endfunction

%!function text = bits_of(values)
%!  text = '-';
%!  if ! isempty(values)
%!    text = strjoin(cellfun(@num2hex, num2cell(double(values)), 'UniformOutput', false), ',');
%!  end
%!endfunction

%!test
%! path = getenv('RICEMATH_PLATES_SHELLS_RESULTS');
%! assert(! isempty(path), 'RICEMATH_PLATES_SHELLS_RESULTS is not set');
%! assert(exist(path, 'file'), 2, ['RICEMATH_PLATES_SHELLS_RESULTS names no file: ' path]);
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! names = bound_names();
%! widths = bound_widths();
%! seen = false(2, numel(names));
%! count = 0;
%! ended = -1;
%! diffs = {};
%! tic();
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if strncmp(line, 'END ', 4)
%!     ended = str2double(line(5:end));
%!     continue;
%!   end
%!   assert(ended, -1, 'data after END');
%!   f = strsplit(line, "\t");
%!   assert(numel(f), 8, 'R column count');
%!   assert(f{1}, 'R');
%!   single_in = strcmp(f{2}, 'f32');
%!   id = str2double(f{3}) + 1;
%!   flat = to_doubles(strsplit(f{5}, ','));
%!   if single_in
%!     flat = single(flat);
%!   end
%!   args = split_args(flat, widths{id});
%!   expected_status = str2double(f{7});
%!   expected_field = f{8};
%!   [r, err] = ricemath_platesshells_call(names{id}, args{:});
%!   got_status = 0;
%!   got_field = '-';
%!   got_bits = '-';
%!   if isempty(err)
%!     parts = struct2cell(r);
%!     got_bits = bits_of(cell2mat(cellfun(@(x) double(x(:))', parts', 'UniformOutput', false)));
%!   else
%!     got_status = err.status;
%!     got_field = '-';
%!     if isfield(err, 'field')
%!       got_field = err.field;
%!     end
%!   end
%!   % The Rust core replays through the wasm order of the output fields: one value each.
%!   if got_status != expected_status || ! strcmp(got_field, expected_field) || ...
%!      ! strcmp(got_bits, f{6})
%!     diffs{end + 1} = sprintf('line %d, %s: status %d/%d, field %s/%s, bits %s/%s', k, ...
%!                              names{id}, got_status, expected_status, got_field, ...
%!                              expected_field, got_bits, f{6});
%!   end
%!   seen(1 + single_in, id) = true;
%!   count = count + 1;
%! end
%! printf('replayed %d lines, %d differences, %.1f s\n', count, numel(diffs), toc());
%! for k = 1:min(10, numel(diffs))
%!   printf('%s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);
%! assert(count, ended, 'the count differs from END');
%! assert(all(seen(:)), 'a bound function has no line');
