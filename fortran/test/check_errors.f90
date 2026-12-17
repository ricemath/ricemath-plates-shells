! Copyright (c) 2026 Kevin J. Rice
!> Input that the C library rejects gives a status and a detail, and the program goes on.
program check_errors
  use, intrinsic :: iso_c_binding
  use ricemath_platesshells
  implicit none
  type(rm_platesshells_plate) :: plate
  type(rm_platesshells_plate_f32) :: plate32
  type(rm_platesshells_result5) :: r5
  type(rm_platesshells_result5_f32) :: r5_32
  type(rm_platesshells_result2) :: r2
  type(rm_platesshells_result_moments) :: rm
  type(rm_platesshells_error_detail) :: d
  integer(c_int32_t) :: st
  integer :: failures

  failures = 0
  plate = rm_platesshells_plate(200.0e9_c_double, 0.01_c_double, 0.3_c_double)
  plate32 = rm_platesshells_plate_f32(200.0e9_c_float, 0.01_c_float, 0.3_c_float)

  ! A negative radius is refused: a status, a detail, and the output is left alone.
  r5 = rm_platesshells_result5(-7.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double)
  st = rm_platesshells_circular_uniform(plate, 0_c_int32_t, -1.0_c_double, 1.0e3_c_double, 0.0_c_double, r5, d)
  call expect(st /= 0, 'negative radius gives a status')
  call expect(rm_platesshells_error_kind(st) == RM_PLATESSHELLS_INVALID_INPUT, 'the kind is invalid input')
  call expect(d%code == st, 'the detail holds the code')
  call expect(abs(r5%w + 7.0_c_double) < 1.0e-12_c_double, 'the output is not written on failure')
  call expect(rm_platesshells_text(rm_platesshells_error_kind_name(st)) == 'invalid_input' .or. &
              len(rm_platesshells_text(rm_platesshells_error_kind_name(st))) > 0, 'the kind has a name')

  ! The same call without a detail (a null pointer in C) also returns the status.
  st = rm_platesshells_circular_uniform(plate, 0_c_int32_t, -1.0_c_double, 1.0e3_c_double, 0.0_c_double, r5)
  call expect(st /= 0, 'status without a detail')

  ! The f32 version.
  st = rm_platesshells_circular_uniform_f32(plate32, 0_c_int32_t, -1.0_c_float, 1.0e3_c_float, 0.0_c_float, r5_32, d)
  call expect(st /= 0, 'f32 negative radius gives a status')

  ! Membrane and series functions.
  st = rm_platesshells_sphere_pressure(1.0e3_c_double, -2.0_c_double, r2, d)
  call expect(st /= 0, 'negative sphere radius gives a status')
  st = rm_platesshells_navier_uniform(plate, [-1.0_c_double, 1.0_c_double], 1.0e3_c_double, &
                                      [0.5_c_double, 0.5_c_double], 5_c_int32_t, rm, d)
  call expect(st /= 0, 'negative plate size gives a status')

  ! A good call still works after the failures.
  st = rm_platesshells_sphere_pressure(1.0e3_c_double, 2.0_c_double, r2, d)
  call expect(st == RM_PLATESSHELLS_OK, 'a valid call succeeds')
  call expect(r2%n_meridian > 0.0_c_double, 'the valid result is positive')
  call expect(len(rm_platesshells_text(rm_platesshells_version())) > 0, 'the version is a text')

  if (failures /= 0) error stop 'error handling checks failed'
  print '(A)', 'error handling checks passed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(A,A)', 'FAILED: ', what
    end if
  end subroutine

end program check_errors
