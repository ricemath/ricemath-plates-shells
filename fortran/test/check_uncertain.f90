! Copyright (c) 2026 Kevin J. Rice
!> Uncertain calls of the generic interface against tests/data/uncertain_reference.tsv, plain-call
!> bits, the near_limit note, a bad std_dev and an error status.
program check_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_platesshells_uncertain
  implicit none
  integer :: failures = 0, rows = 0

  call replay()
  call plain_unchanged()
  call near_limit_note()
  call bad_inputs()
  if (rows < 70) call fail('too few reference rows')
  if (failures /= 0) error stop 'check_uncertain failed'
  print '(a,i0,a)', 'check_uncertain: ', rows, ' reference rows agree'

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(2a)', 'FAIL: ', text
  end subroutine

  logical function close_to(x, y, rel)
    real(c_double), intent(in) :: x, y, rel
    close_to = abs(x - y) <= rel * max(abs(x), abs(y)) + 1.0e-13_c_double
  end function

  !> Split `line` at tabs into `cols`.
  subroutine split_tabs(line, cols, n)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: cols(:)
    integer, intent(out) :: n
    integer :: start, i, k
    allocate (character(len=len(line)) :: cols(8))
    n = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        n = n + 1
        if (n > 8) return
        k = i - start
        cols(n) = ''
        if (k > 0) cols(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine

  subroutine numbers(text, x)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: x(:)
    character(len=len(text)) :: t
    integer :: i
    t = text
    do i = 1, len(t)
      if (t(i:i) == ',') t(i:i) = ' '
    end do
    read (t, *) x
  end subroutine

  subroutine replay()
    character(len=4096) :: line
    character(len=:), allocatable :: cols(:)
    character(len=256) :: path
    integer :: unit, ios, n, k, nin, edge, status
    real(c_double) :: v(9), s(9), g(9), want_sd, want_v
    type(measured) :: m(9)
    type(measured_plate) :: pl
    type(uncertain_result) :: res
    integer :: i
    path = '../tests/data/uncertain_reference.tsv'
    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', path, status=status)
    if (status /= 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) open (newunit=unit, file='tests/data/uncertain_reference.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('reference file not found')
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, cols, n)
      if (n /= 8) cycle
      if (trim(cols(1)) == 'plate') cycle
      nin = 1
      do i = 1, len_trim(cols(3))
        if (cols(3)(i:i) == ',') nin = nin + 1
      end do
      call numbers(trim(cols(3)), v(1:nin))
      call numbers(trim(cols(4)), s(1:nin))
      read (cols(5), *) k
      read (cols(6), *) want_v
      call numbers(trim(cols(7)), g(1:nin))
      read (cols(8), *) want_sd
      edge = 1
      if (trim(cols(2)) == 'ss') edge = 0
      do i = 1, nin
        m(i) = measured(v(i), s(i))
      end do
      pl = measured_plate(m(1), m(2), m(3))
      status = call_named(trim(cols(1)), edge, pl, m, res)
      rows = rows + 1
      if (status /= 0) then
        call fail('status of ' // trim(cols(1)))
        cycle
      end if
      if (.not. close_to(res%value(k + 1), want_v, 1.0e-12_c_double)) call fail('value of ' // trim(cols(1)))
      if (.not. close_to(res%std_dev(k + 1), want_sd, 1.0e-9_c_double)) call fail('std_dev of ' // trim(cols(1)))
      do i = 1, nin
        if (.not. close_to(res%gradient(i, k + 1), g(i), 1.0e-9_c_double)) call fail('gradient of ' // trim(cols(1)))
      end do
    end do
    close (unit)
  end subroutine

  integer function call_named(name, edge, pl, m, res) result(code)
    character(len=*), intent(in) :: name
    integer, intent(in) :: edge
    type(measured_plate), intent(in) :: pl
    type(measured), intent(in) :: m(9)
    type(uncertain_result), intent(out) :: res
    integer(c_int32_t) :: e
    e = int(edge, c_int32_t)
    code = -1
    select case (name)
    case ('circular_uniform')
      code = rm_platesshells_circular_uniform(pl, e, m(4), m(5), m(6), res)
    case ('annular_uniform')
      code = rm_platesshells_annular_uniform(pl, e, m(4), m(5), m(6), m(7), res)
    case ('annular_inner_load')
      code = rm_platesshells_annular_inner_load(pl, e, m(4), m(5), m(6), m(7), res)
    case ('circular_point')
      code = rm_platesshells_circular_point(pl, e, m(4), m(5), m(6), res)
    case ('circular_patch')
      code = rm_platesshells_circular_patch(pl, e, m(4), m(5), m(6), m(7), res)
    case ('spherical_dome_weight')
      code = rm_platesshells_spherical_dome_weight(m(1), m(2), m(3), res)
    case ('spherical_dome_snow')
      code = rm_platesshells_spherical_dome_snow(m(1), m(2), m(3), res)
    case ('conical_roof_weight')
      code = rm_platesshells_conical_roof_weight(m(1), m(2), m(3), res)
    case ('sphere_pressure')
      code = rm_platesshells_sphere_pressure(m(1), m(2), res)
    case ('cylinder_pressure')
      code = rm_platesshells_cylinder_pressure(m(1), m(2), res)
    case ('cone_pressure')
      code = rm_platesshells_cone_pressure(m(1), m(2), m(3), res)
    case ('ellipsoid_pressure')
      code = rm_platesshells_ellipsoid_pressure(m(1), m(2), m(3), m(4), res)
    case ('torus_pressure')
      code = rm_platesshells_torus_pressure(m(1), m(2), m(3), m(4), res)
    case default
      call fail('unknown function ' // name)
    end select
  end function

  !> The plain call under the same name still compiles and the uncertain value has its bits.
  subroutine plain_unchanged()
    type(rm_platesshells_result2) :: plain
    type(uncertain_result) :: res
    integer(c_int32_t) :: a, b
    a = rm_platesshells_sphere_pressure(3.0_c_double, 2.0_c_double, plain)
    b = rm_platesshells_sphere_pressure(measured(3.0_c_double, 0.0_c_double), &
                                        measured(2.0_c_double, 0.0_c_double), res)
    if (a /= 0 .or. b /= 0) call fail('status of plain or uncertain call')
    if (transfer(plain%n_meridian, 0_c_int64_t) /= transfer(res%value(1), 0_c_int64_t)) call fail('value bits')
    if (abs(res%std_dev(1)) > 0.0_c_double) call fail('exact inputs give std_dev 0')
  end subroutine

  subroutine near_limit_note()
    type(uncertain_result) :: res
    integer(c_int32_t) :: code
    ! phi = pi/2 is the top of the range of the snow load: 2 std_dev leave it.
    code = rm_platesshells_spherical_dome_snow(measured(1.0_c_double, 0.0_c_double), &
      measured(2.0_c_double, 0.0_c_double), measured(1.5707_c_double, 0.01_c_double), res)
    if (code /= 0) call fail('near_limit gives status 0')
    if (code == 0) then
      if (index(rm_platesshells_note_text(res, 1), 'near_limit') /= 1) call fail('near_limit note text')
    end if
  end subroutine

  subroutine bad_inputs()
    type(uncertain_result) :: res
    type(rm_platesshells_error_detail) :: detail
    integer(c_int32_t) :: code
    code = rm_platesshells_sphere_pressure(measured(3.0_c_double, -1.0_c_double), &
      measured(2.0_c_double, 0.0_c_double), res, detail=detail)
    if (code == 0) call fail('negative std_dev is an error')
    code = rm_platesshells_sphere_pressure(measured(3.0_c_double, 0.0_c_double), &
      measured(-2.0_c_double, 0.0_c_double), res)
    if (code == 0) call fail('radius below range is an error')
  end subroutine

end program
