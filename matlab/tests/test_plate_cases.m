function test_plate_cases()
    % TEST_PLATE_CASES Given expanded plate loads, check independent tables and errors.
    %   Run with the existing Octave test runner.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function code = edge_code(text, annular)
%! choices = {'ss', 'clamped', 'free'};
%! if annular
%!   choices = {'ss', 'clamped', 'guided', 'free'};
%! end
%! code = find(strcmp(text, choices)) - 1;
%! assert(numel(code), 1);
%!endfunction

%!function replay_expansion(annular, f32)
%! root = fileparts(fileparts(fileparts(which('test_plate_cases'))));
%! file = 'levy_edges';
%! if annular
%!   file = 'annular_edges';
%!   if f32
%!     file = [file '_f32'];
%!   end
%! end
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', [file '.tsv'])), '\n');
%! count = 0;
%! previous = '';
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
%!     continue;
%!   end
%!   f = strsplit(line, '\t');
%!   key = strjoin(f(1:7), '|');
%!   if annular
%!     key = strjoin(f(1:4), '|');
%!   end
%!   if ! strcmp(key, previous)
%!     a = sscanf(strrep(f{4}, ',', ' '), '%f')';
%!     if annular
%!       ed = strsplit(f{2}, ',');
%!       edges = [edge_code(ed{1}, true), edge_code(ed{2}, true)];
%!       args = {a(1:3), edges, a(4), a(5), a(6)};
%!       if strcmp(f{1}, 'annular_ring')
%!         args{end + 1} = a(7);
%!       end
%!       args{end + 1} = a(8);
%!       name = f{1};
%!       if f32
%!         args = cellfun(@single, args, 'UniformOutput', false);
%!       end
%!     else
%!       edges = [edge_code(f{2}, false), edge_code(f{3}, false)];
%!       args = {a(1:3), edges, a(4:5), a(6)};
%!       if strcmp(f{1}, 'hydrostatic')
%!         args{4} = a(6:7);
%!       elseif strcmp(f{1}, 'point')
%!         args{end + 1} = a(7:8);
%!       end
%!       args = [args, {[str2double(f{5}), str2double(f{6})], str2double(f{7})}];
%!       name = ['levy_edges_' f{1}];
%!     end
%!     result = ricemath_platesshells_call(name, args{:});
%!     values = struct2cell(result);
%!     previous = key;
%!   end
%!   if annular
%!     index = str2double(f{5}) + 1;
%!     oracle = str2double(f{7});
%!     precision = eps();
%!     if f32
%!       precision = double(eps(single(1)));
%!     end
%!     bound = str2double(f{9}) * precision * str2double(f{8});
%!   else
%!     index = str2double(f{8}) + 1;
%!     oracle = str2double(f{9});
%!     bound = 1e-10 * str2double(f{10});
%!   end
%!   assert(abs(double(values{index}) - oracle) <= bound, line);
%!   count = count + 1;
%! end
%! assert(count > 1000);
%!endfunction

%!test
%! replay_expansion(true, false);

%!test
%! replay_expansion(true, true);

%!test
%! replay_expansion(false, false);

%!test
%! p = [12,1,.3];
%! names = {'annular_uniform_edges', 'annular_ring', 'levy_edges_uniform', ...
%!          'levy_edges_hydrostatic', 'levy_edges_point'};
%! args = {{p,[1,3],-1,.2,1,.5}, {p,[1,3],1,.2,1,2,.5}, ...
%!         {p,[1,2],[2,3],1,[1,0],0}, {p,[1,2],[2,3],[1,NaN],[1,0],1}, ...
%!         {p,[1,2],[2,3],1,[3,0],[1,0],1}};
%! for k = 1:numel(names)
%!   [result, err] = ricemath_platesshells_call(names{k}, args{k}{:});
%!   assert(isempty(result));
%!   assert(err.kind_name, 'invalid_input');
%! end
