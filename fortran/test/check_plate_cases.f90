! Copyright (c) 2026 Kevin J. Rice
!> Given independent plate rows, Fortran returns the Rust reference values and rejects invalid inputs.
program check_plate_cases
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_finite
  use ricemath_platesshells
  implicit none
  character(len=8192) :: line
  character(len=2048) :: f(10)
  integer :: unit, ios, i, n, start, rows, k, j
  real(c_double) :: a(8), v(5), expected, bound, x, y
  integer(c_int32_t) :: edges(2), st, terms
  type(rm_platesshells_plate) :: plate
  type(rm_platesshells_plate_f32) :: plate32
  type(rm_platesshells_result5) :: r5
  type(rm_platesshells_result5_f32) :: r532
  type(rm_platesshells_result_moments) :: rm
  type(rm_platesshells_result_moments_f32) :: rm32
  type(rm_platesshells_error_detail) :: detail

  do j = 1, 3
    select case (j)
    case (1)
      open(newunit=unit, file='../tests/data/annular_edges.tsv', status='old', action='read')
    case (2)
      open(newunit=unit, file='../tests/data/annular_edges_f32.tsv', status='old', action='read')
    case (3)
      open(newunit=unit, file='../tests/data/levy_edges.tsv', status='old', action='read')
    end select
    rows = 0
    do
      read(unit, '(A)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      n = 1
      start = 1
      f = ''
      do i = 1, len_trim(line)
        if (line(i:i) /= char(9)) cycle
        f(n) = line(start:i-1)
        n = n + 1
        start = i + 1
      end do
      f(n) = trim(line(start:))
      a = 0
      read(f(4), *, iostat=ios) a
      if (ios > 0) error stop "invalid arguments"
      plate = rm_platesshells_plate(a(1), a(2), a(3))
      if (j <= 2) then
        k = index(f(2), ',')
        edges = [edge(f(2)(:k-1), .false.), edge(trim(f(2)(k+1:)), .false.)]
        read(f(5), *) k
        read(f(7), *) expected
        read(f(8), *) bound
        read(f(9), *) x
        bound = bound * x * epsilon(1.0_c_double)
        if (j == 1) then
          if (trim(f(1)) == 'annular_ring') then
            st = rm_platesshells_annular_ring(plate, edges, a(4), a(5), a(6), a(7), a(8), r5, detail)
          else
            st = rm_platesshells_annular_uniform_edges(plate, edges, a(4), a(5), a(6), a(8), r5, detail)
          end if
          v = [r5%w, r5%slope, r5%mr, r5%mt, r5%shear]
        else
          plate32 = rm_platesshells_plate_f32(real(a(1),c_float), real(a(2),c_float), real(a(3),c_float))
          if (trim(f(1)) == 'annular_ring') then
            st = rm_platesshells_annular_ring_f32(plate32, edges, real(a(4),c_float), real(a(5),c_float), &
              real(a(6),c_float), real(a(7),c_float), real(a(8),c_float), r532, detail)
          else
            st = rm_platesshells_annular_uniform_edges_f32(plate32, edges, real(a(4),c_float), real(a(5),c_float), &
              real(a(6),c_float), real(a(8),c_float), r532, detail)
          end if
          v = real([r532%w, r532%slope, r532%mr, r532%mt, r532%shear], c_double)
          bound = bound / epsilon(1.0_c_double) * real(epsilon(1.0_c_float),c_double)
        end if
      else
        edges = [edge(trim(f(2)), .true.), edge(trim(f(3)), .true.)]
        read(f(5), *) x
        read(f(6), *) y
        read(f(7), *) terms
        read(f(8), *) k
        read(f(9), *) expected
        read(f(10), *) bound
        bound = 1e-10_c_double * bound
        select case (trim(f(1)))
        case ('uniform')
          st = rm_platesshells_levy_edges_uniform(plate, edges, a(4:5), a(6), [x,y], terms, rm, detail)
        case ('hydrostatic')
          st = rm_platesshells_levy_edges_hydrostatic(plate, edges, a(4:5), a(6:7), [x,y], terms, rm, detail)
        case ('point')
          st = rm_platesshells_levy_edges_point(plate, edges, a(4:5), a(6), a(7:8), [x,y], terms, rm, detail)
        case default
          error stop 'unknown load'
        end select
        v(1:4) = [rm%w, rm%mx, rm%my, rm%mxy]
      end if
      if (st /= 0) error stop 'unexpected native error'
      if (.not. ieee_is_finite(v(k+1)) .or. abs(v(k+1)-expected) > bound) error stop 'reference bound'
      rows = rows + 1
    end do
    close(unit)
    if (rows < 100) error stop 'missing reference rows'
  end do
  ! Given each load and type, invalid inputs return an input error.
  plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)
  plate32 = rm_platesshells_plate_f32(12.0_c_float, 1.0_c_float, 0.3_c_float)
  edges = [1_c_int32_t, 3_c_int32_t]
  st = rm_platesshells_annular_uniform_edges(plate, &
    edges, -1.0_c_double, 0.2_c_double, 1.0_c_double, 0.5_c_double, r5, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_annular_uniform_edges_f32(plate32, &
    edges, -1.0_c_float, 0.2_c_float, 1.0_c_float, 0.5_c_float, r532, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  edges = [1_c_int32_t, 3_c_int32_t]
  st = rm_platesshells_annular_ring(plate, &
    edges, 1.0_c_double, 0.2_c_double, 1.0_c_double, 2.0_c_double, 0.5_c_double, r5, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_annular_ring_f32(plate32, &
    edges, 1.0_c_float, 0.2_c_float, 1.0_c_float, 2.0_c_float, 0.5_c_float, r532, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  edges = [1_c_int32_t, 2_c_int32_t]
  st = rm_platesshells_levy_edges_uniform(plate, &
    edges, [2.0_c_double,3.0_c_double], 1.0_c_double, [1.0_c_double,0.0_c_double], 0_c_int32_t, rm, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_levy_edges_uniform_f32(plate32, &
    edges, [2.0_c_float,3.0_c_float], 1.0_c_float, [1.0_c_float,0.0_c_float], 0_c_int32_t, rm32, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  edges = [1_c_int32_t, 2_c_int32_t]
  st = rm_platesshells_levy_edges_hydrostatic(plate, &
    edges, [2.0_c_double,3.0_c_double], [1.0_c_double,2.0_c_double], [1.0_c_double,0.0_c_double], 0_c_int32_t, rm, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_levy_edges_hydrostatic_f32(plate32, &
    edges, [2.0_c_float,3.0_c_float], [1.0_c_float,2.0_c_float], [1.0_c_float,0.0_c_float], 0_c_int32_t, rm32, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  edges = [1_c_int32_t, 2_c_int32_t]
  st = rm_platesshells_levy_edges_point(plate, &
    edges, [2.0_c_double,3.0_c_double], 1.0_c_double, [3.0_c_double,0.0_c_double], [1.0_c_double,0.0_c_double], &
    1_c_int32_t, rm, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_levy_edges_point_f32(plate32, &
    edges, [2.0_c_float,3.0_c_float], 1.0_c_float, [3.0_c_float,0.0_c_float], [1.0_c_float,0.0_c_float], &
    1_c_int32_t, rm32, detail)
  if (rm_platesshells_error_kind(st) /= RM_PLATESSHELLS_INVALID_INPUT) error stop 'invalid input accepted'
  st = rm_platesshells_annular_uniform_edges(plate, &
    [1_c_int32_t,3_c_int32_t], 1.0_c_double, 0.2_c_double, 1.0_c_double, 0.5_c_double, r5, detail)
  if (st /= 0) error stop 'page example failed'
  call page_example('annular_uniform_edges', r5%w)
  st = rm_platesshells_annular_ring(plate, &
    [1_c_int32_t,3_c_int32_t], 1.0_c_double, 0.2_c_double, 1.0_c_double, 0.6_c_double, 0.5_c_double, r5, detail)
  if (st /= 0) error stop 'page example failed'
  call page_example('annular_ring', r5%w)
  st = rm_platesshells_levy_edges_uniform(plate, &
    [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], 1.0_c_double, [1.0_c_double,0.0_c_double], &
    21_c_int32_t, rm, detail)
  if (st /= 0) error stop 'page example failed'
  call page_example('levy_edges_uniform', rm%w)
  st = rm_platesshells_levy_edges_hydrostatic(plate, &
    [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], [1.0_c_double,2.0_c_double], [1.0_c_double, &
    0.0_c_double], 21_c_int32_t, rm, detail)
  if (st /= 0) error stop 'page example failed'
  call page_example('levy_edges_hydrostatic', rm%w)
  st = rm_platesshells_levy_edges_point(plate, &
    [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], 1.0_c_double, [1.0_c_double,0.3_c_double], &
    [1.0_c_double,0.0_c_double], 21_c_int32_t, rm, detail)
  if (st /= 0) error stop 'page example failed'
  call page_example('levy_edges_point', rm%w)
  print '(A)', 'plate case reference bounds and page examples passed'
contains
  subroutine page_example(name, value)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: value
    character(len=256) :: expected_line, page_line
    integer :: page_unit, status
    logical :: found
    write(expected_line, '(A,F0.10)') name // ' w=', value
    found = .false.
    open(newunit=page_unit, file='README.md', status='old', action='read')
    do
      read(page_unit, '(A)', iostat=status) page_line
      if (status /= 0) exit
      if (trim(page_line) == trim(expected_line)) found = .true.
    end do
    close(page_unit)
    if (.not. found) error stop 'page output differs'
  end subroutine
  function edge(text, levy) result(value)
    character(len=*), intent(in) :: text
    logical, intent(in) :: levy
    integer(c_int32_t) :: value
    select case (text)
    case ('ss')
      value = 0
    case ('clamped')
      value = 1
    case ('guided')
      value = 2
    case ('free')
      value = 3
      if (levy) value = 2
    case default
      error stop 'unknown edge'
    end select
  end function
end program
