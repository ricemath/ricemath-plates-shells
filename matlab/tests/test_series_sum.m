function test_series_sum()
    % TEST_SERIES_SUM Check callback convergence helpers against closed forms.
    %   Run by run_tests.m.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function names = methods()
%!  names = {'series_sum_st', 'series_sum_aitken'};
%!endfunction

%!function r = call_sum(name, term, max_terms, rel_tol)
%!  r = ricemath_platesshells_call(name, max_terms, rel_tol, term);
%!endfunction

%!function check_error(name, term, max_terms, rel_tol, field)
%!  [r, err] = ricemath_platesshells_call(name, max_terms, rel_tol, term);
%!  assert(isempty(r));
%!  assert(err.kind_name, 'invalid_input');
%!  assert(err.field, field);
%!  try
%!    r = call_sum(name, term, max_terms, rel_tol);
%!    error('test:missing_error', 'expected invalid input');
%!  catch caught
%!    assert(caught.identifier, 'ricemath:platesshells:invalid_input');
%!    assert(! isempty(strfind(caught.message, field)));
%!  end
%!endfunction

%!function value = broken_term(k)
%!  error('test:term_failure', 'term handle failed');
%!endfunction

%!function value = nested_term(k)
%!  inner = ricemath.platesshells.series_sum_aitken(100, 1e-12, @(j) 0.5 ^ j);
%!  assert(inner.sum, 2, 1e-11);
%!  value = (inner.sum / 4) ^ k;
%!endfunction

%!test
%! % Given both wrappers, when summing a geometric series, then closed forms and counts agree.
%! r = ricemath.platesshells.series_sum_st(500, 1e-12, @(k) 0.5 ^ k);
%! assert(abs(r.sum - 2) <= 1e-11 && r.terms < 60);
%! r = ricemath.platesshells.series_sum_aitken(100, 1e-12, @(k) 0.5 ^ k);
%! assert(abs(r.sum - 2) <= 1e-11 && r.terms == 4);
%! listed = ricemath_platesshells_call('functions');
%! for name = methods()
%!   assert(any(strcmp(listed, name{1})));
%!   r = call_sum(name{1}, @(k) single(0.5 ^ k), single(100), single(1e-5));
%!   assert(isa(r.sum, 'double') && abs(r.sum - 2) <= 1e-4);
%! end

%!test
%! % Given slowly converging series, when summed, then Rust reference error bounds hold.
%! r = call_sum('series_sum_st', @(k) 1 / (k + 1) ^ 2, 2000000, 1e-6);
%! assert(abs(r.sum - pi ^ 2 / 6) < 1 / r.terms);
%! r = call_sum('series_sum_st', @(k) (-1) ^ k / (2 * k + 1), 10000, 1e-3);
%! assert(abs(r.sum - pi / 4) <= 1 / (2 * r.terms + 1));
%! r = call_sum('series_sum_aitken', @(k) (-1) ^ k / (2 * k + 1), 10000, 1e-9);
%! assert(abs(r.sum - pi / 4) <= 1e-7 && r.terms < 10000);

%!test
%! % Given invalid controls, when called, then both error forms name the Rust argument.
%! for name = methods()
%!   for tol = [0, -1e-6, NaN, Inf]
%!     check_error(name{1}, @(k) 0.5 ^ k, 100, tol, 'rel_tol');
%!   end
%!   for limit = [-1, 1.5, 4294967296, NaN, Inf, 0]
%!     check_error(name{1}, @(k) 0.5 ^ k, limit, 1e-6, 'max_terms');
%!   end
%!   check_error(name{1}, @(k) 0.5 ^ k, 3, 1e-12, 'max_terms');
%! end
%! check_error('series_sum_aitken', @(k) 0.5 ^ k, 2, 1e-6, 'max_terms');

%!test
%! % Given malformed callback results, when evaluated, then term errors return safely from C.
%! bad = {@(k) NaN, @(k) Inf, @(k) [1 2], @(k) 1 + 1i, ...
%!        @(k) [], @(k) 'x', @(k) struct(), @(k) sparse(1)};
%! for name = methods()
%!   check_error(name{1}, 1, 100, 1e-6, 'term');
%!   for k = 1:numel(bad)
%!     check_error(name{1}, bad{k}, 100, 1e-6, 'term');
%!   end
%!   check_error(name{1}, @(k) realmax, 100, 1e-6, 'sum');
%! end

%!test
%! % Given a throwing handle, when C returns, then the original exception is raised.
%! for name = methods()
%!   for outputs = [1 2]
%!     try
%!       if outputs == 1
%!         r = call_sum(name{1}, @broken_term, 100, 1e-6);
%!       else
%!         [r, err] = ricemath_platesshells_call(name{1}, 100, 1e-6, @broken_term);
%!       end
%!       error('test:missing_error', 'expected callback error');
%!     catch caught
%!       assert(caught.identifier, 'test:term_failure');
%!       assert(! isempty(strfind(caught.message, 'term handle failed')));
%!     end
%!   end
%!   r = call_sum(name{1}, @(k) 0, 5, 1e-9);
%!   assert(r.sum == 0);
%! end

%!test
%! % Given a handle that calls the gateway again, when summed, then contexts stay independent.
%! for name = methods()
%!   r = call_sum(name{1}, @nested_term, 100, 1e-12);
%!   assert(abs(r.sum - 2) <= 1e-11);
%! end
%! r = call_sum('series_sum_st', @(k) 0, 5, 1e-9);
%! assert(r.sum == 0 && r.terms == 1);
%! r = call_sum('series_sum_aitken', @(k) 0, 5, 1e-9);
%! assert(r.sum == 0 && r.terms == 4);
