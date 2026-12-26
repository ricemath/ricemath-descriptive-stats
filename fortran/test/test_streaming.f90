! Replays tests/data/streaming.tsv through the derived types of ricemath_stats_streaming and checks
! invalid input. The data folder is RICEMATH_DATA (default tests/data).
program test_streaming
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_stats_types
  use ricemath_stats_streaming
  implicit none

  integer, parameter :: line_len = 60000, max_n = 4000
  integer :: failures = 0, replayed = 0
  character(len=512) :: dir

  dir = 'tests/data'
  call get_environment_variable('RICEMATH_DATA', dir)
  if (len_trim(dir) == 0) dir = 'tests/data'
  call replay(trim(dir)//'/streaming.tsv')
  call invalid_input()
  print '(a,i0,a,i0,a)', 'streaming: replayed ', replayed, ' rows, ', failures, ' failures'
  if (replayed < 60) failures = failures + 1
  if (failures > 0) error stop 1

contains

  function field(line, k) result(text)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: text
    integer :: i, start, seen
    start = 1
    seen = 0
    do i = 1, len_trim(line)
      if (line(i:i) == char(9)) then
        if (seen == k) then
          text = line(start:i - 1)
          return
        end if
        seen = seen + 1
        start = i + 1
      end if
    end do
    text = line(start:len_trim(line))
  end function field

  subroutine numbers(text, values, n)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    integer, intent(out) :: n
    character(len=:), allocatable :: work
    integer :: i
    work = text
    n = 1
    do i = 1, len(work)
      if (work(i:i) == ',') then
        work(i:i) = ' '
        n = n + 1
      end if
    end do
    read (work, *) values(1:n)
  end subroutine numbers

  function num(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function num

  logical function close_to(a, b, tol, floor)
    real(c_double), intent(in) :: a, b, tol, floor
    close_to = abs(a - b) <= tol * max(abs(b), floor)
  end function close_to

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a,a)', 'FAIL: ', what
    end if
  end subroutine check

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=line_len) :: line
    integer :: unit, ios
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open streaming.tsv'
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      select case (field(line, 0))
      case ('moments'); call row_moments(line)
      case ('weighted'); call row_weighted(line)
      case ('cov'); call row_covariance(line)
      case ('ewm'); call row_exponential(line)
      end select
    end do
    close (unit)
  end subroutine replay

  subroutine row_moments(line)
    character(len=*), intent(in) :: line
    real(c_double) :: xs(max_n), n, mean, m2
    integer :: count, k, pass
    type(rm_moments) :: one, a, b
    type(rm_moments) :: m
    call numbers(field(line, 2), xs, count)
    n = num(field(line, 3)); mean = num(field(line, 4)); m2 = num(field(line, 5))
    call rm_moments_init(one); call rm_moments_init(a); call rm_moments_init(b)
    do k = 1, count
      call rm_moments_push(one, xs(k))
    end do
    call rm_moments_push_array(a, xs(1:count / 2))
    call rm_moments_push_array(b, xs(count / 2 + 1:count))
    call rm_moments_merge(a, b)
    do pass = 1, 2
      if (pass == 1) then
        m = one
      else
        m = a
      end if
      call check(real(rm_moments_count(m), c_double) == n, 'moments count')
      call check(close_to(rm_moments_mean(m), mean, merge(1d-12, 1d-13, pass == 1), 0d0), 'moments mean')
      call check(close_to(rm_moments_variance_population(m), m2 / n, merge(1d-12, 1d-13, pass == 1), 0d0), &
                 'moments variance_population')
      call check(rm_moments_min(m) == num(field(line, 8)), 'moments min')
      call check(rm_moments_max(m) == num(field(line, 9)), 'moments max')
      if (n >= 2) call check(close_to(rm_moments_variance(m), m2 / (n - 1), &
                                      merge(1d-12, 1d-13, pass == 1), 0d0), 'moments variance')
    end do
    replayed = replayed + 1
  end subroutine row_moments

  subroutine row_weighted(line)
    character(len=*), intent(in) :: line
    real(c_double) :: xs(max_n), ws(max_n)
    integer :: count, count2
    type(rm_weighted) :: w
    call numbers(field(line, 2), xs, count)
    call numbers(field(line, 3), ws, count2)
    call rm_weighted_init(w)
    call rm_weighted_push_array(w, xs(1:count), ws(1:count))
    call check(close_to(rm_weighted_sum_of_weights(w), num(field(line, 4)), 1d-13, 0d0), 'weighted sum')
    call check(close_to(rm_weighted_mean(w), num(field(line, 5)), 1d-13, 0d0), 'weighted mean')
    call check(close_to(rm_weighted_variance(w), num(field(line, 6)) / num(field(line, 4)), 1d-12, 0d0), &
               'weighted variance')
    replayed = replayed + 1
  end subroutine row_weighted

  subroutine row_covariance(line)
    character(len=*), intent(in) :: line
    real(c_double) :: xs(max_n), ys(max_n), sxx, sxy
    integer :: count, count2
    type(rm_covariance) :: c
    call numbers(field(line, 2), xs, count)
    call numbers(field(line, 3), ys, count2)
    sxx = num(field(line, 6)); sxy = num(field(line, 8))
    call rm_covariance_init(c)
    call rm_covariance_push_array(c, xs(1:count), ys(1:count))
    call check(close_to(rm_covariance_slope(c), sxy / sxx, 1d-12, 1d0), 'covariance slope')
    call check(close_to(rm_covariance_covariance(c), sxy / real(count - 1, c_double), 1d-12, 1d0), 'covariance')
    replayed = replayed + 1
  end subroutine row_covariance

  subroutine row_exponential(line)
    character(len=*), intent(in) :: line
    real(c_double) :: xs(max_n)
    integer :: count
    type(rm_exponential) :: e
    call numbers(field(line, 3), xs, count)
    call rm_exponential_init(e, num(field(line, 2)))
    call rm_exponential_push_array(e, xs(1:count))
    call check(close_to(rm_exponential_mean(e), num(field(line, 4)), 1d-13, 1d0), 'exponential mean')
    replayed = replayed + 1
  end subroutine row_exponential

  subroutine invalid_input()
    type(rm_moments) :: m
    type(rm_moments_f32) :: s
    type(rm_exponential) :: e
    integer(c_int32_t) :: stat
    real(c_double) :: v
    real(c_float) :: f
    call rm_moments_init(m)
    call rm_moments_push(m, ieee_value(1d0, ieee_quiet_nan), stat)
    call check(iand(stat, 255_c_int32_t) == RM_INVALID_INPUT, 'nan push is rejected')
    v = rm_moments_mean(m, stat)
    call check(stat /= RM_OK, 'empty mean is an error')
    call rm_exponential_init(e, 0d0, stat)
    call check(iand(stat, 255_c_int32_t) == RM_INVALID_INPUT, 'alpha zero is rejected')
    call rm_moments_f32_init(s)
    call rm_moments_f32_push_array(s, [1.0, 2.0, 4.0])
    f = rm_moments_f32_mean(s, stat)
    call check(stat == RM_OK .and. abs(f - 7.0 / 3.0) < 1e-5, 'f32 mean')
    replayed = replayed + 1
  end subroutine invalid_input

end program test_streaming
