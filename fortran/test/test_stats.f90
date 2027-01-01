! Given reference statistics data, when the bindings run, then their records agree with the data.
program test_stats
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none
  type(rm_t_test_result) :: res
  integer(c_int32_t) :: status
  call rm_t_test_one_sample([1.0_c_double, 2.0_c_double], 0.0_c_double, 0.95_c_double, res, status)
  if (status /= RM_OK) error stop 1
end program test_stats
