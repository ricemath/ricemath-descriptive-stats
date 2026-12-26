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

  ! The kind of the limits of the ratio of two means (field kind of rm_ratio_result).
  ! A limit that the kind does not give is NaN; test it with rm_limit_exists.
  integer(c_int32_t), parameter :: RM_RATIO_BOUNDED = 0
  integer(c_int32_t), parameter :: RM_RATIO_OUTSIDE = 1
  integer(c_int32_t), parameter :: RM_RATIO_AT_MOST = 2
  integer(c_int32_t), parameter :: RM_RATIO_AT_LEAST = 3
  integer(c_int32_t), parameter :: RM_RATIO_UNLIMITED = 4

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

  type, bind(c) :: rm_categorical
    real(c_double) :: statistic = 0
    real(c_double) :: df = 0
    real(c_double) :: p_value = 0
    real(c_double) :: min_expected = 0
  end type rm_categorical

  type, bind(c) :: rm_categorical_f32
    real(c_float) :: statistic = 0
    real(c_float) :: df = 0
    real(c_float) :: p_value = 0
    real(c_float) :: min_expected = 0
  end type rm_categorical_f32

  type, bind(c) :: rm_interval
    real(c_double) :: lower = 0
    real(c_double) :: upper = 0
  end type rm_interval

  type, bind(c) :: rm_interval_f32
    real(c_float) :: lower = 0
    real(c_float) :: upper = 0
  end type rm_interval_f32

  type, bind(c) :: rm_line_fit
    real(c_double) :: slope = 0
    real(c_double) :: intercept = 0
    real(c_double) :: slope_se = 0
    real(c_double) :: intercept_se = 0
    real(c_double) :: covariance = 0
    real(c_double) :: r_squared = 0
    real(c_double) :: residual_sd = 0
    real(c_double) :: t_slope = 0
    real(c_double) :: p_slope = 0
    real(c_double) :: df = 0
  end type rm_line_fit

  type, bind(c) :: rm_line_fit_f32
    real(c_float) :: slope = 0
    real(c_float) :: intercept = 0
    real(c_float) :: slope_se = 0
    real(c_float) :: intercept_se = 0
    real(c_float) :: covariance = 0
    real(c_float) :: r_squared = 0
    real(c_float) :: residual_sd = 0
    real(c_float) :: t_slope = 0
    real(c_float) :: p_slope = 0
    real(c_float) :: df = 0
  end type rm_line_fit_f32
  type, bind(c) :: rm_origin_fit
    real(c_double) :: slope = 0
    real(c_double) :: slope_se = 0
    real(c_double) :: r_squared = 0
    real(c_double) :: residual_sd = 0
    real(c_double) :: t_slope = 0
    real(c_double) :: p_slope = 0
    real(c_double) :: df = 0
  end type rm_origin_fit

  type, bind(c) :: rm_origin_fit_f32
    real(c_float) :: slope = 0
    real(c_float) :: slope_se = 0
    real(c_float) :: r_squared = 0
    real(c_float) :: residual_sd = 0
    real(c_float) :: t_slope = 0
    real(c_float) :: p_slope = 0
    real(c_float) :: df = 0
  end type rm_origin_fit_f32
  type, bind(c) :: rm_band
    real(c_double) :: estimate = 0
    real(c_double) :: conf_lower = 0
    real(c_double) :: conf_upper = 0
    real(c_double) :: pred_lower = 0
    real(c_double) :: pred_upper = 0
  end type rm_band

  type, bind(c) :: rm_band_f32
    real(c_float) :: estimate = 0
    real(c_float) :: conf_lower = 0
    real(c_float) :: conf_upper = 0
    real(c_float) :: pred_lower = 0
    real(c_float) :: pred_upper = 0
  end type rm_band_f32
  type, bind(c) :: rm_fit_summary
    real(c_double) :: r_squared = 0
    real(c_double) :: residual_sd = 0
    real(c_double) :: df = 0
  end type rm_fit_summary

  type, bind(c) :: rm_fit_summary_f32
    real(c_float) :: r_squared = 0
    real(c_float) :: residual_sd = 0
    real(c_float) :: df = 0
  end type rm_fit_summary_f32
  type, bind(c) :: rm_theil_sen_fit
    real(c_double) :: slope = 0
    real(c_double) :: intercept = 0
    real(c_double) :: slope_lower = 0
    real(c_double) :: slope_upper = 0
  end type rm_theil_sen_fit

  type, bind(c) :: rm_theil_sen_fit_f32
    real(c_float) :: slope = 0
    real(c_float) :: intercept = 0
    real(c_float) :: slope_lower = 0
    real(c_float) :: slope_upper = 0
  end type rm_theil_sen_fit_f32
  type, bind(c) :: rm_ad_k_result
    real(c_double) :: statistic = 0
    real(c_double) :: mean = 0
    real(c_double) :: variance = 0
    real(c_double) :: p_value = 0
  end type rm_ad_k_result
  type, bind(c) :: rm_kaplan_meier_fit
    integer(c_size_t) :: steps = 0
    real(c_double) :: below_first = 0
    real(c_double) :: below_first_variance = 0
  end type rm_kaplan_meier_fit
  type, bind(c) :: rm_kaplan_meier_mean_fit
    real(c_double) :: mean = 0
    real(c_double) :: variance = 0
    integer(c_int32_t) :: restricted = 0
  end type rm_kaplan_meier_mean_fit
  type, bind(c) :: rm_logrank_result
    real(c_double) :: score = 0
    real(c_double) :: variance = 0
    real(c_double) :: statistic = 0
    real(c_double) :: p_value = 0
  end type rm_logrank_result
  type, bind(c) :: rm_censored_kendall_result
    real(c_double) :: tau = 0
    real(c_double) :: score = 0
    real(c_double) :: variance = 0
    real(c_double) :: statistic = 0
    real(c_double) :: p_value = 0
  end type rm_censored_kendall_result
  type, bind(c) :: rm_ratio_result
    real(c_double) :: ratio = 0
    real(c_double) :: df = 0
    real(c_double) :: t_quantile = 0
    real(c_double) :: lower = 0
    real(c_double) :: upper = 0
    real(c_double) :: up_to = 0
    real(c_double) :: from = 0
    integer(c_int32_t) :: kind = 0
  end type rm_ratio_result
  type, bind(c) :: rm_ad_k_result_f32
    real(c_float) :: statistic = 0
    real(c_float) :: mean = 0
    real(c_float) :: variance = 0
    real(c_float) :: p_value = 0
  end type rm_ad_k_result_f32
  type, bind(c) :: rm_kaplan_meier_fit_f32
    integer(c_size_t) :: steps = 0
    real(c_float) :: below_first = 0
    real(c_float) :: below_first_variance = 0
  end type rm_kaplan_meier_fit_f32
  type, bind(c) :: rm_kaplan_meier_mean_fit_f32
    real(c_float) :: mean = 0
    real(c_float) :: variance = 0
    integer(c_int32_t) :: restricted = 0
  end type rm_kaplan_meier_mean_fit_f32
  type, bind(c) :: rm_logrank_result_f32
    real(c_float) :: score = 0
    real(c_float) :: variance = 0
    real(c_float) :: statistic = 0
    real(c_float) :: p_value = 0
  end type rm_logrank_result_f32
  type, bind(c) :: rm_censored_kendall_result_f32
    real(c_float) :: tau = 0
    real(c_float) :: score = 0
    real(c_float) :: variance = 0
    real(c_float) :: statistic = 0
    real(c_float) :: p_value = 0
  end type rm_censored_kendall_result_f32
  type, bind(c) :: rm_ratio_result_f32
    real(c_float) :: ratio = 0
    real(c_float) :: df = 0
    real(c_float) :: t_quantile = 0
    real(c_float) :: lower = 0
    real(c_float) :: upper = 0
    real(c_float) :: up_to = 0
    real(c_float) :: from = 0
    integer(c_int32_t) :: kind = 0
  end type rm_ratio_result_f32
end module ricemath_stats_types
