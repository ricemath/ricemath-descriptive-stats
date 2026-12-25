! Running histogram and quantile sketch: one call for a whole array, merge, skip forms and invalid input.
! The expected values come from a direct count and the exact order statistic of the same data.
program test_running_quantiles
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_stats_types
  use ricemath_stats_streaming
  implicit none

  integer, parameter :: n = 3000, bins = 100
  real(c_double) :: data(n), edges(bins + 1), ordered(n)
  integer :: failures = 0, i

  do i = 1, n
    data(i) = real(mod(i * 7919 + 13, 10007), c_double) / 10007.0_c_double * 999.0_c_double - 400.0_c_double
  end do
  do i = 1, bins + 1
    edges(i) = -400.0_c_double + 10.0_c_double * real(i - 1, c_double)
  end do
  ordered = data
  call sort(ordered)
  call replay_and_merge()
  call skip_forms()
  call invalid_input()
  print '(a,i0,a)', 'running quantiles: ', failures, ' failures'
  if (failures > 0) error stop 1

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL ', what
    end if
  end subroutine check

  subroutine sort(a)
    real(c_double), intent(inout) :: a(:)
    real(c_double) :: t
    integer :: j, k
    do j = 2, size(a)
      t = a(j)
      k = j - 1
      do while (k >= 1)
        if (a(k) <= t) exit
        a(k + 1) = a(k)
        k = k - 1
      end do
      a(k + 1) = t
    end do
  end subroutine sort

  function exact(q) result(v)
    real(c_double), intent(in) :: q
    real(c_double) :: v
    v = ordered(max(ceiling(q * real(n, c_double)), 1))
  end function exact

  subroutine direct_counts(xs, counts)
    real(c_double), intent(in) :: xs(:)
    integer(c_int64_t), intent(out) :: counts(bins)
    integer :: j, k
    counts = 0
    do j = 1, size(xs)
      do k = 1, bins
        if (xs(j) >= edges(k) .and. xs(j) < edges(k + 1)) counts(k) = counts(k) + 1
      end do
    end do
  end subroutine direct_counts

  subroutine replay_and_merge()
    type(rm_histogram) :: h, a, b
    type(rm_sketch) :: s, sa, sb
    integer(c_int64_t) :: ch(bins), ca(bins), cb(bins), want(bins), p(2048), ng(2048), pa(2048), na(2048), pb(2048), nb(2048)
    real(c_double) :: lo, hi, v, w, probs(4) = [0.01_c_double, 0.5_c_double, 0.95_c_double, 0.99_c_double]
    integer(c_int32_t) :: st, holds
    integer :: k
    call direct_counts(data, want)
    call rm_histogram_init(h, edges, ch, st)
    call check(st == RM_OK, 'histogram init')
    call rm_histogram_push_array(h, data, st)
    call check(st == RM_OK .and. all(ch == want), 'histogram counts equal a direct count')
    call rm_sketch_init(s, 0.01_c_double, 1.0d-3, p, ng, st)
    call check(st == RM_OK, 'sketch init')
    call rm_sketch_push_array(s, data, st)
    do k = 1, 4
      v = rm_sketch_quantile(s, probs(k), holds, st)
      call check(st == RM_OK .and. holds == 1, 'sketch bound holds')
      call check(abs(v - exact(probs(k))) <= 0.01_c_double * abs(exact(probs(k))), 'sketch quantile within the error')
      call rm_histogram_quantile_bins(h, probs(k), lo, hi, st)
      call check(st == RM_OK .and. lo <= exact(probs(k)) .and. exact(probs(k)) <= hi, 'histogram bin holds the quantile')
    end do
    call rm_histogram_init(a, edges, ca)
    call rm_histogram_init(b, edges, cb)
    call rm_histogram_push_array(a, data(:1000))
    call rm_histogram_push_array(b, data(1001:))
    call rm_histogram_merge(a, b, st)
    call check(st == RM_OK .and. all(ca == ch), 'histogram merge equals one pass')
    call rm_sketch_init(sa, 0.01_c_double, 1.0d-3, pa, na)
    call rm_sketch_init(sb, 0.01_c_double, 1.0d-3, pb, nb)
    call rm_sketch_push_array(sa, data(:1000))
    call rm_sketch_push_array(sb, data(1001:))
    call rm_sketch_merge(sa, sb, st)
    v = rm_sketch_quantile(sa, 0.5_c_double)
    w = rm_sketch_quantile(s, 0.5_c_double)
    call check(st == RM_OK .and. v == w, 'sketch merge equals one pass')
  end subroutine replay_and_merge

  subroutine skip_forms()
    type(rm_histogram) :: h, g
    type(rm_sketch) :: s, t
    integer(c_int64_t) :: c1(bins), c2(bins), p1(512), n1(512), p2(512), n2(512), skipped
    real(c_double) :: dirty(n + 3)
    integer(c_int32_t) :: st
    dirty(:n) = data
    dirty(n + 1) = ieee_value(1.0_c_double, ieee_quiet_nan)
    dirty(n + 2) = ieee_value(1.0_c_double, ieee_positive_inf)
    dirty(n + 3) = ieee_value(1.0_c_double, ieee_quiet_nan)
    call rm_histogram_init(h, edges, c1)
    call rm_histogram_init(g, edges, c2)
    call rm_histogram_push_array_skipping(h, dirty, skipped, st)
    call check(st == RM_OK .and. skipped == 3, 'histogram skip count')
    call rm_histogram_push_array(g, data)
    call check(all(c1 == c2), 'histogram skip equals clean')
    call rm_sketch_init(s, 0.01_c_double, 1.0d-3, p1, n1)
    call rm_sketch_init(t, 0.01_c_double, 1.0d-3, p2, n2)
    call rm_sketch_push_array_skipping(s, dirty, skipped, st)
    call check(st == RM_OK .and. skipped == 3, 'sketch skip count')
    call rm_sketch_push_array(t, data)
    call check(rm_sketch_quantile(s, 0.9_c_double) == rm_sketch_quantile(t, 0.9_c_double), 'sketch skip equals clean')
  end subroutine skip_forms

  subroutine invalid_input()
    type(rm_histogram) :: h
    type(rm_sketch) :: s
    integer(c_int64_t) :: c(bins), p(8), q(8), skipped
    real(c_double) :: empty(0), lo, hi, v
    integer(c_int32_t) :: st
    call rm_histogram_init(h, edges, c)
    call rm_histogram_push_array(h, empty, st)
    call check(st == RM_OK .and. all(c == 0), 'empty array is accepted')
    call rm_histogram_quantile_bins(h, 0.5_c_double, lo, hi, st)
    call check(st /= RM_OK .and. ieee_is_nan(lo), 'empty histogram has no quantile')
    call rm_histogram_push_array(h, [1.0_c_double, ieee_value(1.0_c_double, ieee_quiet_nan)], st)
    call check(st == RM_INVALID_INPUT .and. all(c == 0), 'strict form rejects NaN before any change')
    call rm_histogram_push_array_skipping(h, empty, skipped, st)
    call check(st == RM_OK .and. skipped == 0, 'skip form accepts an empty array')
    call rm_histogram_init(h, [2.0_c_double, 1.0_c_double], c(:1), st)
    call check(st == RM_INVALID_INPUT, 'edges must increase')
    call rm_sketch_init(s, 2.0_c_double, 1.0d-3, p, q, st)
    call check(st == RM_INVALID_INPUT, 'relative error out of range')
    call rm_sketch_init(s, 0.01_c_double, 1.0d-3, p, q)
    v = rm_sketch_quantile(s, 0.5_c_double, stat=st)
    call check(st /= RM_OK .and. ieee_is_nan(v), 'empty sketch has no quantile')
    call rm_sketch_push_array(s, [1.0_c_double])
    v = rm_sketch_quantile(s, 1.5_c_double, stat=st)
    call check(st == RM_INVALID_INPUT, 'quantile above 1')
  end subroutine invalid_input

end program test_running_quantiles
