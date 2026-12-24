! Copyright (c) 2026 Kevin J. Rice
!> series_sum_st and series_sum_aitken with Fortran callbacks, against the closed forms of tests/convergence.rs.
program check_series
  use, intrinsic :: iso_c_binding
  use ricemath_platesshells
  implicit none
  real(c_double), parameter :: pi = 3.141592653589793238462643_c_double
  real(c_double) :: s
  integer(c_int32_t) :: n, st
  type(rm_platesshells_error_detail) :: d
  integer :: failures

  failures = 0

  s = 0.0_c_double
  st = rm_platesshells_series_sum_st(geometric, c_null_ptr, 500_c_int32_t, 1.0e-12_c_double, s, n, d)
  call expect(st == 0, 'st geometric status')
  call expect(abs(s - 2.0_c_double) <= 1.0e-11_c_double .and. n < 60, 'st geometric sum is 2')

  st = rm_platesshells_series_sum_st(leibniz, c_null_ptr, 10000_c_int32_t, 1.0e-3_c_double, s, n)
  call expect(st == 0, 'st leibniz status')
  call expect(abs(s - pi / 4.0_c_double) <= 1.0_c_double / (2.0_c_double * n + 1.0_c_double), 'st leibniz tail bound')

  st = rm_platesshells_series_sum_aitken(geometric, c_null_ptr, 100_c_int32_t, 1.0e-12_c_double, s, n, d)
  call expect(st == 0, 'aitken geometric status')
  call expect(abs(s - 2.0_c_double) <= 1.0e-11_c_double, 'aitken geometric sum is 2')

  st = rm_platesshells_series_sum_aitken(leibniz, c_null_ptr, 10000_c_int32_t, 1.0e-9_c_double, s, n, d)
  call expect(st == 0, 'aitken leibniz status')
  call expect(abs(s - pi / 4.0_c_double) <= 1.0e-8_c_double, 'aitken leibniz sum is pi/4')

  ! Invalid input: no terms, a bad tolerance, too few terms for Aitken. The output stays as it was.
  s = -7.0_c_double
  st = rm_platesshells_series_sum_st(geometric, c_null_ptr, 0_c_int32_t, 1.0e-6_c_double, s, n, d)
  call expect(st /= 0 .and. rm_platesshells_error_kind(st) == RM_PLATESSHELLS_INVALID_INPUT, 'st zero terms refused')
  call expect(abs(s + 7.0_c_double) < 1.0e-12_c_double, 'st output kept on failure')
  st = rm_platesshells_series_sum_st(geometric, c_null_ptr, 10_c_int32_t, 0.0_c_double, s, n, d)
  call expect(st /= 0, 'st zero tolerance refused')
  st = rm_platesshells_series_sum_aitken(geometric, c_null_ptr, 2_c_int32_t, 1.0e-6_c_double, s, n, d)
  call expect(st /= 0, 'aitken max_terms 2 refused')

  if (failures > 0) then
    print '(a,i0,a)', 'check_series: ', failures, ' failed'
    error stop 1
  end if
  print '(a)', 'check_series: all passed'

contains

  function geometric(k, ctx) bind(c) result(term)
    integer(c_int32_t), value :: k
    type(c_ptr), value :: ctx
    real(c_double) :: term
    if (.false. .and. c_associated(ctx)) continue
    term = 0.5_c_double**k
  end function

  function leibniz(k, ctx) bind(c) result(term)
    integer(c_int32_t), value :: k
    type(c_ptr), value :: ctx
    real(c_double) :: term
    if (.false. .and. c_associated(ctx)) continue
    term = 1.0_c_double / (2.0_c_double * k + 1.0_c_double)
    if (mod(k, 2) == 1) term = -term
  end function

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine

end program check_series
