! Copyright (c) 2026 Kevin J. Rice
!> Term callbacks for check_series: module procedures, so no trampoline is needed.
module series_terms
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: geometric, leibniz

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

end module series_terms
