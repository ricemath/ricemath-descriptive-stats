! Types shared with the C library, laid out as in capi/include/ricemath_descriptive_stats.h.
module ricemath_stats_types
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_OK = 0
  integer(c_int32_t), parameter :: RM_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_NO_VALUE = 2
  integer(c_int32_t), parameter :: RM_NULL_POINTER = 3
  integer(c_int32_t), parameter :: RM_PANIC = 4
  integer(c_int32_t), parameter :: RM_UNKNOWN_ERROR = 5

  type, bind(c) :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  type, bind(c) :: rm_test_result
    real(c_double) :: statistic = 0
    real(c_double) :: p_value = 0
  end type rm_test_result

  type, bind(c) :: rm_test_result_f32
    real(c_float) :: statistic = 0
    real(c_float) :: p_value = 0
  end type rm_test_result_f32

  type, bind(c) :: rm_interval
    real(c_double) :: lower = 0
    real(c_double) :: upper = 0
  end type rm_interval

  type, bind(c) :: rm_interval_f32
    real(c_float) :: lower = 0
    real(c_float) :: upper = 0
  end type rm_interval_f32
end module ricemath_stats_types
