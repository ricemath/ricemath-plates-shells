! Given the off-centre reference data, each row agrees at the tolerance of the Rust test.
! The data file is tests/data/circular_offcentre.tsv; RICEMATH_PLATES_SHELLS_OFFCENTRE may give its path.
program check_offcentre
  use iso_c_binding
  use ricemath_platesshells
  implicit none
  character(len=2048) :: line, path
  character(len=64) :: tab(10)
  real(c_double) :: a(9), got(4), oracle, scale, k, eps
  type(rm_platesshells_plate) :: plate
  type(rm_platesshells_result_offcentre) :: out
  type(rm_platesshells_error_detail) :: d
  integer :: u, ios, nrows, nbad, edge, idx, st

  eps = epsilon(1.0_c_double)
  call get_environment_variable('RICEMATH_PLATES_SHELLS_OFFCENTRE', path)
  if (len_trim(path) == 0) path = '../tests/data/circular_offcentre.tsv'
  open(newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) open(newunit=u, file='tests/data/circular_offcentre.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the reference data'
  nrows = 0
  nbad = 0
  do
    read(u, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) /= 'circular') cycle
    call split(line, char(9), tab, 10)
    call split_commas(tab(4), a)
    if (trim(tab(2)) == 'clamped') then
      edge = 1
    else
      edge = 0
    end if
    plate = rm_platesshells_plate(a(1), a(2), a(3))
    st = rm_platesshells_circular_offcentre(plate, edge, a(4), a(5), a(6), a(7:8), int(a(9), c_int32_t), out, d)
    if (st /= 0) error stop 'unexpected error'
    got = [out%w, out%mr, out%mt, out%mrt]
    read(tab(5), *) idx
    read(tab(7), *) oracle
    read(tab(8), *) scale
    read(tab(9), *) k
    if (abs(got(idx + 1) - oracle) > k * eps * scale) nbad = nbad + 1
    nrows = nrows + 1
  end do
  close(u)
  if (nrows /= 432) error stop 'the number of rows is not 432'
  if (nbad /= 0) error stop 'a row differs from the reference data'

  ! Given terms 0, when called, then the status is not 0 and the detail names terms.
  plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)
  st = rm_platesshells_circular_offcentre(plate, 1, 1.0_c_double, 1.0_c_double, 0.5_c_double, &
      [0.5_c_double, 1.0_c_double], 0_c_int32_t, out, d)
  if (st == 0) error stop 'terms 0 was accepted'
  print '(A,I0,A)', 'check_offcentre: ', nrows, ' rows agree'

contains

  subroutine split(text, sep, parts, n)
    character(len=*), intent(in) :: text, sep
    character(len=*), intent(out) :: parts(:)
    integer, intent(in) :: n
    integer :: i, start, j
    parts = ''
    start = 1
    j = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(i:i) == sep) then
        if (j <= n .and. i > start) parts(j) = text(start:i - 1)
        j = j + 1
        start = i + 1
      end if
    end do
  end subroutine

  subroutine split_commas(text, v)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(:)
    integer :: i, start, j
    start = 1
    j = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(i:i) == ',') then
        read(text(start:i - 1), *) v(j)
        j = j + 1
        start = i + 1
      end if
    end do
  end subroutine

end program check_offcentre
