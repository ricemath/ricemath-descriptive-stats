! Delivery times in minutes: the mean, a straight-line fit, a Kolmogorov tail probability, then an error.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none
  real(c_double) :: minutes(7), res, x(5), y(5)
  type(rm_line_fit) :: fit
  type(rm_error_detail) :: detail
  real(c_double) :: edges(3), tail
  integer(c_size_t) :: counts(2), inside
  integer(c_int32_t) :: status

  minutes = [31.0_c_double, 28.0_c_double, 35.0_c_double, 29.0_c_double, 90.0_c_double, &
             33.0_c_double, 30.0_c_double]
  call rm_mean(minutes, res, status)
  print '(a,f9.4)', 'mean   ', res
  x = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double, 5.0_c_double]
  y = [2.0_c_double, 4.0_c_double, 5.0_c_double, 4.0_c_double, 5.0_c_double]
  call rm_linear_fit(x, y, fit, status)
  print '(a,f9.4)', 'slope  ', fit%slope
  print '(a,f9.4)', 'r2     ', fit%r_squared
  call rm_kolmogorov_sf(1.0_c_double, tail, status)
  print '(a,f9.4)', 'kolmo  ', tail
  edges = [40.0_c_double, 30.0_c_double, 20.0_c_double]
  call rm_histogram_counts(minutes, edges, counts, inside, status, detail)
  print '(a,i0,a)', 'status ', rm_error_kind(status), ' '//rm_error_kind_name(status)
  print '(a)', 'field '//rm_detail_field(detail)
  print '(a)', 'reason '//rm_detail_reason(detail)
end program example
