! Copyright (c) 2026 Kevin J. Rice
!> Fortran binding of the C library of capi/ (header capi/include/ricemath_platesshells.h).
!> Each C function is declared here with the same name. A function returns 0, or
!> kind + 256 * (position + 1). The last argument `detail` is optional: leave it out for a null pointer.
module ricemath_platesshells
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_PLATESSHELLS_OK = 0
  integer(c_int32_t), parameter, public :: RM_PLATESSHELLS_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_PLATESSHELLS_NULL_POINTER = 2
  integer(c_int32_t), parameter, public :: RM_PLATESSHELLS_PANIC = 3
  integer(c_int32_t), parameter, public :: RM_PLATESSHELLS_UNKNOWN_ERROR = 4

  type, bind(c), public :: rm_platesshells_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type

  type, bind(c), public :: rm_platesshells_plate
    real(c_double) :: e, h, nu
  end type
  type, bind(c), public :: rm_platesshells_result5
    real(c_double) :: w, slope, mr, mt, shear
  end type
  type, bind(c), public :: rm_platesshells_result4
    real(c_double) :: w, slope, mx, qx
  end type
  type, bind(c), public :: rm_platesshells_result2
    real(c_double) :: n_meridian, n_hoop
  end type
  type, bind(c), public :: rm_platesshells_result_moments
    real(c_double) :: w, mx, my, mxy
  end type
  type, bind(c), public :: rm_platesshells_result_offcentre
    real(c_double) :: w, mr, mt, mrt
  end type

  type, bind(c), public :: rm_platesshells_plate_f32
    real(c_float) :: e, h, nu
  end type
  type, bind(c), public :: rm_platesshells_result5_f32
    real(c_float) :: w, slope, mr, mt, shear
  end type
  type, bind(c), public :: rm_platesshells_result4_f32
    real(c_float) :: w, slope, mx, qx
  end type
  type, bind(c), public :: rm_platesshells_result2_f32
    real(c_float) :: n_meridian, n_hoop
  end type
  type, bind(c), public :: rm_platesshells_result_moments_f32
    real(c_float) :: w, mx, my, mxy
  end type
  type, bind(c), public :: rm_platesshells_result_offcentre_f32
    real(c_float) :: w, mr, mt, mrt
  end type

  public :: rm_platesshells_error_kind, rm_platesshells_error_kind_name, rm_platesshells_version
  public :: rm_platesshells_text
  public :: rm_platesshells_term_fn
  public :: rm_platesshells_series_sum_st
  public :: rm_platesshells_series_sum_aitken

  public :: rm_platesshells_annular_uniform_edges
  public :: rm_platesshells_annular_uniform_edges_f32
  public :: rm_platesshells_annular_ring
  public :: rm_platesshells_annular_ring_f32
  public :: rm_platesshells_levy_edges_uniform
  public :: rm_platesshells_levy_edges_uniform_f32
  public :: rm_platesshells_levy_edges_hydrostatic
  public :: rm_platesshells_levy_edges_hydrostatic_f32
  public :: rm_platesshells_levy_edges_point
  public :: rm_platesshells_levy_edges_point_f32

  abstract interface
    !> The term callback: gets the index k (from 0) and the context pointer, gives the term.
    !> An error must not leave this function: the C call must not see a Fortran error stop.
    function rm_platesshells_term_fn(k, ctx) bind(c) result(term)
      import
      integer(c_int32_t), value :: k
      type(c_ptr), value :: ctx
      real(c_double) :: term
    end function
  end interface

  interface
    function rm_platesshells_series_sum_st(term, ctx, max_terms, rel_tol, out_sum, out_terms, detail) &
        bind(c, name='rm_platesshells_series_sum_st') result(code)
      import
      procedure(rm_platesshells_term_fn) :: term
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: max_terms
      real(c_double), value :: rel_tol
      real(c_double), intent(inout) :: out_sum
      integer(c_int32_t), intent(inout) :: out_terms
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_series_sum_aitken(term, ctx, max_terms, rel_tol, out_sum, out_terms, detail) &
        bind(c, name='rm_platesshells_series_sum_aitken') result(code)
      import
      procedure(rm_platesshells_term_fn) :: term
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: max_terms
      real(c_double), value :: rel_tol
      real(c_double), intent(inout) :: out_sum
      integer(c_int32_t), intent(inout) :: out_terms
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface

  interface
    function rm_platesshells_annular_uniform_edges(plate, edges, a, b, q, r, out, detail) &
        bind(c, name='rm_platesshells_annular_uniform_edges') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: q
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_uniform_edges_f32(plate, edges, a, b, q, r, out, detail) &
        bind(c, name='rm_platesshells_annular_uniform_edges_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: q
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_ring(plate, edges, a, b, p, c, r, out, detail) &
        bind(c, name='rm_platesshells_annular_ring') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: p
      real(c_double), value :: c
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_ring_f32(plate, edges, a, b, p, c, r, out, detail) &
        bind(c, name='rm_platesshells_annular_ring_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: p
      real(c_float), value :: c
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_uniform(plate, edges, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_uniform') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: q
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_uniform_f32(plate, edges, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_uniform_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: q
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_hydrostatic(plate, edges, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_hydrostatic') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_double), intent(in) :: dims(2)
      real(c_double), intent(in) :: q(2)
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_hydrostatic_f32(plate, edges, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_hydrostatic_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_float), intent(in) :: dims(2)
      real(c_float), intent(in) :: q(2)
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_point(plate, edges, dims, p, load_at, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_point') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: p
      real(c_double), intent(in) :: load_at(2)
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_edges_point_f32(plate, edges, dims, p, load_at, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_edges_point_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), intent(in) :: edges(2)
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: p
      real(c_float), intent(in) :: load_at(2)
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(inout) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_uniform(plate, edge, a, q, r, out, detail) &
        bind(c, name='rm_platesshells_circular_uniform') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: q
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_uniform_f32(plate, edge, a, q, r, out, detail) &
        bind(c, name='rm_platesshells_circular_uniform_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: q
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_uniform(plate, edge, a, b, q, r, out, detail) &
        bind(c, name='rm_platesshells_annular_uniform') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: q
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_uniform_f32(plate, edge, a, b, q, r, out, detail) &
        bind(c, name='rm_platesshells_annular_uniform_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: q
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_inner_load(plate, edge, a, b, p, r, out, detail) &
        bind(c, name='rm_platesshells_annular_inner_load') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: p
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_annular_inner_load_f32(plate, edge, a, b, p, r, out, detail) &
        bind(c, name='rm_platesshells_annular_inner_load_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: p
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_point(plate, edge, a, p, r, out, detail) &
        bind(c, name='rm_platesshells_circular_point') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: p
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_point_f32(plate, edge, a, p, r, out, detail) &
        bind(c, name='rm_platesshells_circular_point_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: p
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_patch(plate, edge, a, q, c, r, out, detail) &
        bind(c, name='rm_platesshells_circular_patch') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: q
      real(c_double), value :: c
      real(c_double), value :: r
      type(rm_platesshells_result5), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_patch_f32(plate, edge, a, q, c, r, out, detail) &
        bind(c, name='rm_platesshells_circular_patch_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: q
      real(c_float), value :: c
      real(c_float), value :: r
      type(rm_platesshells_result5_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cylinder_edge(plate, radius, loads, x, out, detail) &
        bind(c, name='rm_platesshells_cylinder_edge') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), value :: radius
      real(c_double), intent(in) :: loads(2)
      real(c_double), value :: x
      type(rm_platesshells_result4), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cylinder_edge_f32(plate, radius, loads, x, out, detail) &
        bind(c, name='rm_platesshells_cylinder_edge_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), value :: radius
      real(c_float), intent(in) :: loads(2)
      real(c_float), value :: x
      type(rm_platesshells_result4_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_spherical_dome_weight(g, radius, phi, out, detail) &
        bind(c, name='rm_platesshells_spherical_dome_weight') result(code)
      import
      real(c_double), value :: g
      real(c_double), value :: radius
      real(c_double), value :: phi
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_spherical_dome_weight_f32(g, radius, phi, out, detail) &
        bind(c, name='rm_platesshells_spherical_dome_weight_f32') result(code)
      import
      real(c_float), value :: g
      real(c_float), value :: radius
      real(c_float), value :: phi
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_spherical_dome_snow(s, radius, phi, out, detail) &
        bind(c, name='rm_platesshells_spherical_dome_snow') result(code)
      import
      real(c_double), value :: s
      real(c_double), value :: radius
      real(c_double), value :: phi
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_spherical_dome_snow_f32(s, radius, phi, out, detail) &
        bind(c, name='rm_platesshells_spherical_dome_snow_f32') result(code)
      import
      real(c_float), value :: s
      real(c_float), value :: radius
      real(c_float), value :: phi
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_conical_roof_weight(g, alpha, s, out, detail) &
        bind(c, name='rm_platesshells_conical_roof_weight') result(code)
      import
      real(c_double), value :: g
      real(c_double), value :: alpha
      real(c_double), value :: s
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_conical_roof_weight_f32(g, alpha, s, out, detail) &
        bind(c, name='rm_platesshells_conical_roof_weight_f32') result(code)
      import
      real(c_float), value :: g
      real(c_float), value :: alpha
      real(c_float), value :: s
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_simply_supported(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_simply_supported') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: q
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_simply_supported_f32(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_simply_supported_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: q
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_clamped(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_clamped') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: q
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_levy_clamped_f32(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_levy_clamped_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: q
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_offcentre(plate, edge, a, p, c, at, terms, out, detail) &
        bind(c, name='rm_platesshells_circular_offcentre') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_double), value :: a
      real(c_double), value :: p
      real(c_double), value :: c
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_offcentre), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_circular_offcentre_f32(plate, edge, a, p, c, at, terms, out, detail) &
        bind(c, name='rm_platesshells_circular_offcentre_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      integer(c_int32_t), value :: edge
      real(c_float), value :: a
      real(c_float), value :: p
      real(c_float), value :: c
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_offcentre_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_sphere_pressure(p, radius, out, detail) &
        bind(c, name='rm_platesshells_sphere_pressure') result(code)
      import
      real(c_double), value :: p
      real(c_double), value :: radius
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_sphere_pressure_f32(p, radius, out, detail) &
        bind(c, name='rm_platesshells_sphere_pressure_f32') result(code)
      import
      real(c_float), value :: p
      real(c_float), value :: radius
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cylinder_pressure(p, radius, out, detail) &
        bind(c, name='rm_platesshells_cylinder_pressure') result(code)
      import
      real(c_double), value :: p
      real(c_double), value :: radius
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cylinder_pressure_f32(p, radius, out, detail) &
        bind(c, name='rm_platesshells_cylinder_pressure_f32') result(code)
      import
      real(c_float), value :: p
      real(c_float), value :: radius
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cone_pressure(p, alpha, r0, out, detail) &
        bind(c, name='rm_platesshells_cone_pressure') result(code)
      import
      real(c_double), value :: p
      real(c_double), value :: alpha
      real(c_double), value :: r0
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_cone_pressure_f32(p, alpha, r0, out, detail) &
        bind(c, name='rm_platesshells_cone_pressure_f32') result(code)
      import
      real(c_float), value :: p
      real(c_float), value :: alpha
      real(c_float), value :: r0
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_ellipsoid_pressure(p, a, b, phi, out, detail) &
        bind(c, name='rm_platesshells_ellipsoid_pressure') result(code)
      import
      real(c_double), value :: p
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: phi
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_ellipsoid_pressure_f32(p, a, b, phi, out, detail) &
        bind(c, name='rm_platesshells_ellipsoid_pressure_f32') result(code)
      import
      real(c_float), value :: p
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: phi
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_torus_pressure(p, a, r0, phi, out, detail) &
        bind(c, name='rm_platesshells_torus_pressure') result(code)
      import
      real(c_double), value :: p
      real(c_double), value :: a
      real(c_double), value :: r0
      real(c_double), value :: phi
      type(rm_platesshells_result2), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_torus_pressure_f32(p, a, r0, phi, out, detail) &
        bind(c, name='rm_platesshells_torus_pressure_f32') result(code)
      import
      real(c_float), value :: p
      real(c_float), value :: a
      real(c_float), value :: r0
      real(c_float), value :: phi
      type(rm_platesshells_result2_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_uniform(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_uniform') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: q
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_uniform_f32(plate, dims, q, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_uniform_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: q
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_patch(plate, dims, q, patch, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_patch') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: q
      real(c_double), intent(in) :: patch(4)
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_patch_f32(plate, dims, q, patch, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_patch_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: q
      real(c_float), intent(in) :: patch(4)
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_point(plate, dims, p, load, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_point') result(code)
      import
      type(rm_platesshells_plate), intent(in) :: plate
      real(c_double), intent(in) :: dims(2)
      real(c_double), value :: p
      real(c_double), intent(in) :: load(2)
      real(c_double), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_navier_point_f32(plate, dims, p, load, at, terms, out, detail) &
        bind(c, name='rm_platesshells_navier_point_f32') result(code)
      import
      type(rm_platesshells_plate_f32), intent(in) :: plate
      real(c_float), intent(in) :: dims(2)
      real(c_float), value :: p
      real(c_float), intent(in) :: load(2)
      real(c_float), intent(in) :: at(2)
      integer(c_int32_t), value :: terms
      type(rm_platesshells_result_moments_f32), intent(out) :: out
      type(rm_platesshells_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function rm_platesshells_error_kind(code) bind(c, name='rm_platesshells_error_kind') result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function
    function rm_platesshells_error_kind_name(code) &
      bind(c, name='rm_platesshells_error_kind_name') result(name)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: name
    end function
    function rm_platesshells_version() bind(c, name='rm_platesshells_version') result(text)
      import
      type(c_ptr) :: text
    end function
  end interface

  public :: rm_platesshells_circular_uniform, &
    rm_platesshells_circular_uniform_f32, &
    rm_platesshells_annular_uniform, &
    rm_platesshells_annular_uniform_f32, &
    rm_platesshells_annular_inner_load, &
    rm_platesshells_annular_inner_load_f32, &
    rm_platesshells_circular_point, &
    rm_platesshells_circular_point_f32, &
    rm_platesshells_circular_patch, &
    rm_platesshells_circular_patch_f32, &
    rm_platesshells_cylinder_edge, &
    rm_platesshells_cylinder_edge_f32, &
    rm_platesshells_spherical_dome_weight, &
    rm_platesshells_spherical_dome_weight_f32, &
    rm_platesshells_spherical_dome_snow, &
    rm_platesshells_spherical_dome_snow_f32, &
    rm_platesshells_conical_roof_weight, &
    rm_platesshells_conical_roof_weight_f32, &
    rm_platesshells_levy_simply_supported, &
    rm_platesshells_levy_simply_supported_f32, &
    rm_platesshells_levy_clamped, &
    rm_platesshells_levy_clamped_f32, &
    rm_platesshells_circular_offcentre, &
    rm_platesshells_circular_offcentre_f32, &
    rm_platesshells_sphere_pressure, &
    rm_platesshells_sphere_pressure_f32, &
    rm_platesshells_cylinder_pressure, &
    rm_platesshells_cylinder_pressure_f32, &
    rm_platesshells_cone_pressure, &
    rm_platesshells_cone_pressure_f32, &
    rm_platesshells_ellipsoid_pressure, &
    rm_platesshells_ellipsoid_pressure_f32, &
    rm_platesshells_torus_pressure, &
    rm_platesshells_torus_pressure_f32, &
    rm_platesshells_navier_uniform, &
    rm_platesshells_navier_uniform_f32, &
    rm_platesshells_navier_patch, &
    rm_platesshells_navier_patch_f32, &
    rm_platesshells_navier_point, &
    rm_platesshells_navier_point_f32

contains

  !> Copy a 0 terminated C text (a c_ptr of the library) into a Fortran string.
  function rm_platesshells_text(ptr) result(text)
    type(c_ptr), intent(in) :: ptr
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(ptr)) then
      text = ''
      return
    end if
    call c_f_pointer(ptr, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function

end module ricemath_platesshells
