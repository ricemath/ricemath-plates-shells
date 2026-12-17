! Copyright (c) 2026 Kevin J. Rice
!> Replay of the R rows of the native fixture results (a tab separated file named by the
!> environment variable RICEMATH_PLATES_SHELLS_RESULTS): every row is called through the Fortran
!> module and its result bits, status and field must equal the row.
program check_replay
  use, intrinsic :: iso_c_binding
  use ricemath_platesshells
  implicit none
  character(len=8192) :: line
  character(len=1024) :: path
  character(len=4) :: prec
  character(len=64) :: label, field_text
  character(len=4096) :: args_text, out_text, status_text
  integer :: unit, ios, nrows, nbad, fn, tab(7), i, status_expected, k
  integer :: nres
  real(c_double) :: a(32), res(8)
  character(len=17) :: got(8), want(8)
  integer(c_int32_t) :: st
  type(rm_platesshells_error_detail) :: d

  call get_environment_variable('RICEMATH_PLATES_SHELLS_RESULTS', path)
  if (len_trim(path) == 0) error stop 'RICEMATH_PLATES_SHELLS_RESULTS is not set'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the results file'
  nrows = 0
  nbad = 0
  do
    read (unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:2) /= 'R' // char(9)) cycle
    ! columns: R, precision, function, label, arguments, output, status, field
    k = 0
    do i = 1, len_trim(line)
      if (line(i:i) == char(9) .and. k < 7) then
        k = k + 1
        tab(k) = i
      end if
    end do
    if (k /= 7) error stop 'bad column count'
    prec = line(tab(1) + 1:tab(2) - 1)
    read (line(tab(2) + 1:tab(3) - 1), *) fn
    label = line(tab(3) + 1:tab(4) - 1)
    args_text = line(tab(4) + 1:tab(5) - 1)
    out_text = line(tab(5) + 1:tab(6) - 1)
    status_text = line(tab(6) + 1:tab(7) - 1)
    field_text = line(tab(7) + 1:len_trim(line))
    read (status_text, *) status_expected
    call decode_all(args_text, a)
    call call_function(trim(prec), fn, a, res, nres, st, d)
    nrows = nrows + 1
    if (st /= status_expected) then
      nbad = nbad + 1
      print '(A,A,A,I0,A,I0)', 'status differs: ', trim(label), ' got ', st, ' want ', status_expected
      cycle
    end if
    if (st /= 0) then
      if (trim(field_text) /= c_text(d%field)) then
        nbad = nbad + 1
        print '(A,A,A,A)', 'field differs: ', trim(label), ' got ', c_text(d%field)
      end if
      cycle
    end if
    call split_hex(out_text, want, k)
    if (k /= nres) then
      nbad = nbad + 1
      print '(A,A)', 'result count differs: ', trim(label)
      cycle
    end if
    do i = 1, nres
      got(i) = bits_text(res(i))
      if (got(i) /= want(i)) then
        nbad = nbad + 1
        print '(A,A,A,A,A,A)', 'bits differ: ', trim(label), ' got ', trim(got(i)), ' want ', trim(want(i))
        exit
      end if
    end do
  end do
  close (unit)
  print '(A,I0,A,I0,A)', 'replayed ', nrows, ' rows, ', nbad, ' differences'
  if (nrows == 0 .or. nbad /= 0) error stop 'fixture replay failed'

contains

  function c_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: n
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
    if (n == 0) text = '-'
  end function

  function hex_value(word) result(v)
    character(len=*), intent(in) :: word
    integer(c_int64_t) :: v
    integer :: j, nib
    v = 0
    do j = 1, 16
      nib = index('0123456789abcdef', word(j:j)) - 1
      if (nib < 0) error stop 'bad hex digit'
      v = ior(ishft(v, 4), int(nib, c_int64_t))
    end do
  end function

  function bits_text(x) result(text)
    real(c_double), intent(in) :: x
    character(len=17) :: text
    character(len=16) :: hex
    integer(c_int64_t) :: v
    integer :: j, nib
    character(len=16), parameter :: digits = '0123456789abcdef'
    v = transfer(x, v)
    do j = 1, 16
      nib = int(iand(ishft(v, -4 * (16 - j)), 15_c_int64_t)) + 1
      hex(j:j) = digits(nib:nib)
    end do
    text = hex
  end function

  subroutine split_hex(text, words, n)
    character(len=*), intent(in) :: text
    character(len=17), intent(out) :: words(8)
    integer, intent(out) :: n
    integer :: p
    n = 0
    words = ''
    if (trim(text) == '-') return
    p = 1
    do while (p + 15 <= len_trim(text))
      n = n + 1
      words(n) = text(p:p + 15)
      p = p + 17
    end do
  end subroutine

  subroutine decode_all(text, values)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    integer :: p, n
    integer(c_int64_t) :: v
    values = 0
    n = 0
    p = 1
    do while (p + 15 <= len_trim(text))
      n = n + 1
      v = hex_value(text(p:p + 15))
      values(n) = transfer(v, values(n))
      p = p + 17
    end do
  end subroutine

  subroutine call_function(precision, f, a, res, n, st, d)
    character(len=*), intent(in) :: precision
    integer, intent(in) :: f
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(out) :: res(8)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: st
    type(rm_platesshells_error_detail), intent(inout) :: d

    type(rm_platesshells_plate) :: plate
    type(rm_platesshells_result5) :: r5
    type(rm_platesshells_result4) :: r4
    type(rm_platesshells_result2) :: r2
    type(rm_platesshells_result_moments) :: rm
    type(rm_platesshells_plate_f32) :: plate_f32
    type(rm_platesshells_result5_f32) :: r5_f32
    type(rm_platesshells_result4_f32) :: r4_f32
    type(rm_platesshells_result2_f32) :: r2_f32
    type(rm_platesshells_result_moments_f32) :: rm_f32
    real(c_float) :: t32(8)
    res = 0
    st = -1
    n = 0
    d%field = c_null_char

    if (precision == 'f64') then
      select case (f)
      case (0)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_circular_uniform(plate, &
            int(a(4), c_int32_t), &
            real(a(5), c_double), &
            real(a(6), c_double), &
            real(a(7), c_double), &
            r5, &
            d)
        if (st == 0) res(1:5) = transfer(r5, res(1:5))
        n = 5
      case (1)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_annular_uniform(plate, &
            int(a(4), c_int32_t), &
            real(a(5), c_double), &
            real(a(6), c_double), &
            real(a(7), c_double), &
            real(a(8), c_double), &
            r5, &
            d)
        if (st == 0) res(1:5) = transfer(r5, res(1:5))
        n = 5
      case (2)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_annular_inner_load(plate, &
            int(a(4), c_int32_t), &
            real(a(5), c_double), &
            real(a(6), c_double), &
            real(a(7), c_double), &
            real(a(8), c_double), &
            r5, &
            d)
        if (st == 0) res(1:5) = transfer(r5, res(1:5))
        n = 5
      case (3)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_circular_point(plate, &
            int(a(4), c_int32_t), &
            real(a(5), c_double), &
            real(a(6), c_double), &
            real(a(7), c_double), &
            r5, &
            d)
        if (st == 0) res(1:5) = transfer(r5, res(1:5))
        n = 5
      case (4)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_circular_patch(plate, &
            int(a(4), c_int32_t), &
            real(a(5), c_double), &
            real(a(6), c_double), &
            real(a(7), c_double), &
            real(a(8), c_double), &
            r5, &
            d)
        if (st == 0) res(1:5) = transfer(r5, res(1:5))
        n = 5
      case (5)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_cylinder_edge(plate, &
            real(a(4), c_double), &
            real(a(5:6), c_double), &
            real(a(7), c_double), &
            r4, &
            d)
        if (st == 0) res(1:4) = transfer(r4, res(1:4))
        n = 4
      case (6)

        st = rm_platesshells_spherical_dome_weight(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (7)

        st = rm_platesshells_spherical_dome_snow(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (8)

        st = rm_platesshells_conical_roof_weight(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (9)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_levy_simply_supported(plate, &
            real(a(4:5), c_double), &
            real(a(6), c_double), &
            real(a(7:8), c_double), &
            int(a(9), c_int32_t), &
            rm, &
            d)
        if (st == 0) res(1:4) = transfer(rm, res(1:4))
        n = 4
      case (10)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_levy_clamped(plate, &
            real(a(4:5), c_double), &
            real(a(6), c_double), &
            real(a(7:8), c_double), &
            int(a(9), c_int32_t), &
            rm, &
            d)
        if (st == 0) res(1:4) = transfer(rm, res(1:4))
        n = 4
      case (11)

        st = rm_platesshells_sphere_pressure(real(a(1), c_double), &
            real(a(2), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (12)

        st = rm_platesshells_cylinder_pressure(real(a(1), c_double), &
            real(a(2), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (13)

        st = rm_platesshells_cone_pressure(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (14)

        st = rm_platesshells_ellipsoid_pressure(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            real(a(4), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (15)

        st = rm_platesshells_torus_pressure(real(a(1), c_double), &
            real(a(2), c_double), &
            real(a(3), c_double), &
            real(a(4), c_double), &
            r2, &
            d)
        if (st == 0) res(1:2) = transfer(r2, res(1:2))
        n = 2
      case (16)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_navier_uniform(plate, &
            real(a(4:5), c_double), &
            real(a(6), c_double), &
            real(a(7:8), c_double), &
            int(a(9), c_int32_t), &
            rm, &
            d)
        if (st == 0) res(1:4) = transfer(rm, res(1:4))
        n = 4
      case (17)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_navier_patch(plate, &
            real(a(4:5), c_double), &
            real(a(6), c_double), &
            real(a(7:10), c_double), &
            real(a(11:12), c_double), &
            int(a(13), c_int32_t), &
            rm, &
            d)
        if (st == 0) res(1:4) = transfer(rm, res(1:4))
        n = 4
      case (18)
        plate = rm_platesshells_plate(real(a(1), c_double), real(a(2), c_double), real(a(3), c_double))
        st = rm_platesshells_navier_point(plate, &
            real(a(4:5), c_double), &
            real(a(6), c_double), &
            real(a(7:8), c_double), &
            real(a(9:10), c_double), &
            int(a(11), c_int32_t), &
            rm, &
            d)
        if (st == 0) res(1:4) = transfer(rm, res(1:4))
        n = 4
      end select
    else
      select case (f)
      case (0)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_circular_uniform_f32(plate_f32, &
            int(a(4), c_int32_t), &
            real(a(5), c_float), &
            real(a(6), c_float), &
            real(a(7), c_float), &
            r5_f32, &
            d)
        if (st == 0) then
          t32(1:5) = transfer(r5_f32, t32(1:5))
          res(1:5) = real(t32(1:5), c_double)
        end if
        n = 5
      case (1)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_annular_uniform_f32(plate_f32, &
            int(a(4), c_int32_t), &
            real(a(5), c_float), &
            real(a(6), c_float), &
            real(a(7), c_float), &
            real(a(8), c_float), &
            r5_f32, &
            d)
        if (st == 0) then
          t32(1:5) = transfer(r5_f32, t32(1:5))
          res(1:5) = real(t32(1:5), c_double)
        end if
        n = 5
      case (2)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_annular_inner_load_f32(plate_f32, &
            int(a(4), c_int32_t), &
            real(a(5), c_float), &
            real(a(6), c_float), &
            real(a(7), c_float), &
            real(a(8), c_float), &
            r5_f32, &
            d)
        if (st == 0) then
          t32(1:5) = transfer(r5_f32, t32(1:5))
          res(1:5) = real(t32(1:5), c_double)
        end if
        n = 5
      case (3)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_circular_point_f32(plate_f32, &
            int(a(4), c_int32_t), &
            real(a(5), c_float), &
            real(a(6), c_float), &
            real(a(7), c_float), &
            r5_f32, &
            d)
        if (st == 0) then
          t32(1:5) = transfer(r5_f32, t32(1:5))
          res(1:5) = real(t32(1:5), c_double)
        end if
        n = 5
      case (4)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_circular_patch_f32(plate_f32, &
            int(a(4), c_int32_t), &
            real(a(5), c_float), &
            real(a(6), c_float), &
            real(a(7), c_float), &
            real(a(8), c_float), &
            r5_f32, &
            d)
        if (st == 0) then
          t32(1:5) = transfer(r5_f32, t32(1:5))
          res(1:5) = real(t32(1:5), c_double)
        end if
        n = 5
      case (5)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_cylinder_edge_f32(plate_f32, &
            real(a(4), c_float), &
            real(a(5:6), c_float), &
            real(a(7), c_float), &
            r4_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(r4_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      case (6)

        st = rm_platesshells_spherical_dome_weight_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (7)

        st = rm_platesshells_spherical_dome_snow_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (8)

        st = rm_platesshells_conical_roof_weight_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (9)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_levy_simply_supported_f32(plate_f32, &
            real(a(4:5), c_float), &
            real(a(6), c_float), &
            real(a(7:8), c_float), &
            int(a(9), c_int32_t), &
            rm_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(rm_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      case (10)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_levy_clamped_f32(plate_f32, &
            real(a(4:5), c_float), &
            real(a(6), c_float), &
            real(a(7:8), c_float), &
            int(a(9), c_int32_t), &
            rm_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(rm_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      case (11)

        st = rm_platesshells_sphere_pressure_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (12)

        st = rm_platesshells_cylinder_pressure_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (13)

        st = rm_platesshells_cone_pressure_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (14)

        st = rm_platesshells_ellipsoid_pressure_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            real(a(4), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (15)

        st = rm_platesshells_torus_pressure_f32(real(a(1), c_float), &
            real(a(2), c_float), &
            real(a(3), c_float), &
            real(a(4), c_float), &
            r2_f32, &
            d)
        if (st == 0) then
          t32(1:2) = transfer(r2_f32, t32(1:2))
          res(1:2) = real(t32(1:2), c_double)
        end if
        n = 2
      case (16)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_navier_uniform_f32(plate_f32, &
            real(a(4:5), c_float), &
            real(a(6), c_float), &
            real(a(7:8), c_float), &
            int(a(9), c_int32_t), &
            rm_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(rm_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      case (17)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_navier_patch_f32(plate_f32, &
            real(a(4:5), c_float), &
            real(a(6), c_float), &
            real(a(7:10), c_float), &
            real(a(11:12), c_float), &
            int(a(13), c_int32_t), &
            rm_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(rm_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      case (18)
        plate_f32 = rm_platesshells_plate_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float))
        st = rm_platesshells_navier_point_f32(plate_f32, &
            real(a(4:5), c_float), &
            real(a(6), c_float), &
            real(a(7:8), c_float), &
            real(a(9:10), c_float), &
            int(a(11), c_int32_t), &
            rm_f32, &
            d)
        if (st == 0) then
          t32(1:4) = transfer(rm_f32, t32(1:4))
          res(1:4) = real(t32(1:4), c_double)
        end if
        n = 4
      end select
    end if
  end subroutine

end program check_replay
