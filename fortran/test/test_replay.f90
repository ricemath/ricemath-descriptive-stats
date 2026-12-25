! Replays the cases of tests/fixtures/values.tsv for the functions of this package, then checks the
! rejected inputs. Run it from the repository root, or pass the fixture folder as the first argument.
program test_replay
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none

  integer, parameter :: max_values = 20000, max_samples = 200
  character(len=32) :: sample_name(max_samples)
  integer :: sample_start(max_samples), sample_count(max_samples)
  real(c_double) :: pool(max_values)
  integer :: n_samples = 0, n_pool = 0
  integer :: failures = 0, replayed = 0
  character(len=512) :: dir

  dir = 'tests/fixtures'
  if (command_argument_count() > 0) call get_command_argument(1, dir)
  call load_samples(trim(dir)//'/samples.tsv')
  call replay_values(trim(dir)//'/values.tsv')
  call rejected_inputs()
  call identities()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' fixture rows, ', failures, ' failures'
  if (replayed < 100) then
    print '(a)', 'FAIL: too few fixture rows were replayed'
    failures = failures + 1
  end if
  if (failures > 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(2a)', 'FAIL: ', text
  end subroutine fail

  ! Split a line at tabs; returns the number of fields.
  subroutine split_tabs(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    start = 1
    fields = ''
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        if (n < size(fields)) then
          n = n + 1
          if (i > start) fields(n) = line(start:min(i - 1, start + 63))
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine load_samples(path)
    character(len=*), intent(in) :: path
    character(len=1024) :: line
    character(len=64) :: f(5)
    integer :: unit, ios, n
    real(c_double) :: v
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', path
      error stop 2
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:7) == 'sample'//achar(9)) cycle
      call split_tabs(line, f, n)
      if (n < 3) cycle
      read (f(3), *) v
      if (n_samples == 0) then
        call add_sample(f(1))
      else if (trim(f(1)) /= trim(sample_name(n_samples))) then
        call add_sample(f(1))
      end if
      n_pool = n_pool + 1
      pool(n_pool) = v
      sample_count(n_samples) = sample_count(n_samples) + 1
    end do
    close (unit)
  end subroutine load_samples

  subroutine add_sample(name)
    character(len=*), intent(in) :: name
    n_samples = n_samples + 1
    sample_name(n_samples) = name
    sample_start(n_samples) = n_pool + 1
    sample_count(n_samples) = 0
  end subroutine add_sample

  ! The values of a named sample; the sample "empty" has none.
  subroutine get_sample(name, values, found)
    character(len=*), intent(in) :: name
    real(c_double), allocatable, intent(out) :: values(:)
    logical, intent(out) :: found
    integer :: i
    found = .false.
    allocate (values(0))
    if (name == 'empty') then
      found = .true.
      return
    end if
    do i = 1, n_samples
      if (trim(sample_name(i)) == name) then
        values = pool(sample_start(i):sample_start(i) + sample_count(i) - 1)
        found = .true.
        return
      end if
    end do
  end subroutine get_sample

  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function number

  subroutine replay_values(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    character(len=64) :: f(13)
    character(len=64) :: first, second
    real(c_double), allocatable :: x(:), y(:), work(:), scratch(:)
    real(c_double) :: res, expect, tol
    integer(c_int32_t) :: status
    type(rm_error_detail) :: detail
    integer :: unit, ios, n, plus, slash
    logical :: found, ok
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', path
      error stop 2
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:9) == 'function'//achar(9)) cycle
      call split_tabs(line, f, n)
      if (n < 12) cycle
      select case (trim(f(1)))
      case ('mean', 'variance', 'skewness', 'kurtosis', 'median', 'quantile', 'mad', &
            'pearson', 'kendall_tau_b')
      case default
        cycle
      end select
      slash = index(f(2), '/')
      plus = index(f(2), '+')
      if (plus > 0) then
        first = f(2)(1:plus - 1)
        second = f(2)(plus + 1:slash - 1)
      else
        first = f(2)(1:slash - 1)
        second = ''
      end if
      call get_sample(trim(first), x, found)
      if (.not. found) cycle
      if (plus > 0) call get_sample(trim(second), y, found)
      if (.not. found) cycle
      work = x
      allocate (scratch(max(size(x), 1)))
      status = -1
      res = 0
      select case (trim(f(1)))
      case ('mean')
        call rm_mean(x, res, status, detail)
      case ('variance')
        call rm_variance(x, int(nint(number(f(3))), c_int32_t), res, status, detail)
      case ('skewness')
        call rm_skewness(x, int(nint(number(f(3))), c_int32_t), res, status, detail)
      case ('kurtosis')
        call rm_kurtosis(x, int(nint(number(f(3))), c_int32_t), res, status, detail)
      case ('median')
        call rm_median(work, res, status, detail)
      case ('quantile')
        call rm_quantile(work, number(f(3)), int(nint(number(f(4))) - 1, c_int32_t), res, status, detail)
      case ('mad')
        call rm_mad(work, scratch, res, status, detail)
      case ('pearson')
        call rm_pearson(x, y, res, status, detail)
      case ('kendall_tau_b')
        call rm_kendall_tau_b(x, y, res, status, detail)
      end select
      deallocate (scratch)
      replayed = replayed + 1
      if (trim(f(8)) == '-') then
        expect = number(f(9))
        tol = number(f(12)) * epsilon(1.0_c_double) * number(f(11))
        ok = status == RM_OK
        if (ok) ok = abs(res - expect) <= tol
      else if (f(8)(1:7) == 'NoValue') then
        ok = rm_error_kind(status) == RM_NO_VALUE
      else
        ok = rm_error_kind(status) == RM_INVALID_INPUT
      end if
      if (.not. ok) call fail(trim(f(1))//' '//trim(f(2))//' '//trim(f(3))//' '//trim(f(8)))
    end do
    close (unit)
  end subroutine replay_values

  ! Given input the C library rejects, the call returns a status and the program goes on.
  subroutine rejected_inputs()
    real(c_double) :: empty(0), bad(3), res
    real(c_double) :: a(2), b(3)
    integer(c_int32_t) :: status
    type(rm_error_detail) :: detail
    call rm_mean(empty, res, status, detail)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('empty mean is rejected')
    if (rm_error_kind_name(status) /= 'invalid_input') call fail('error kind name')
    if (rm_detail_field(detail) /= 'data') call fail('detail field is data')
    if (len(rm_detail_reason(detail)) == 0) call fail('detail reason is not empty')
    bad = [1.0_c_double, ieee_nan(), 3.0_c_double]
    call rm_median(bad, res, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('NaN median is rejected')
    a = [1.0_c_double, 2.0_c_double]
    b = [1.0_c_double, 2.0_c_double, 3.0_c_double]
    call rm_pearson(a, b, res, status)
    if (rm_error_kind(status) == RM_OK) call fail('different lengths are rejected')
    call rm_quantile(b, 2.0_c_double, 0_c_int32_t, res, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('p above one is rejected')
    if (len(rm_version()) == 0) call fail('version text')
  end subroutine rejected_inputs

  function ieee_nan() result(v)
    real(c_double) :: v
    v = transfer(int(z'7FF8000000000000', c_int64_t), v)
  end function ieee_nan

  ! Functions that the fixture rows above do not cover: results must agree with each other.
  subroutine identities()
    real(c_double) :: data(5), sorted(5), q1, q2, m, wm, fm, r
    real(c_double) :: weights(5), scratch(15), ranks(5), orig(5)
    integer(c_size_t) :: order(5)
    integer(c_int64_t) :: table(4)
    type(rm_test_result) :: test
    type(rm_interval) :: interval
    integer(c_int32_t) :: status
    data = [4.0_c_double, 1.0_c_double, 3.0_c_double, 5.0_c_double, 2.0_c_double]
    weights = 1.0_c_double
    orig = data
    sorted = data
    call rm_sort_values(sorted, status)
    if (status /= RM_OK .or. any(sorted /= [1.0_c_double, 2.0_c_double, 3.0_c_double, &
                                            4.0_c_double, 5.0_c_double])) call fail('sort_values')
    call rm_quantile(data, 0.3_c_double, 6_c_int32_t, q1, status)
    call rm_quantile_sorted(sorted, 0.3_c_double, 6_c_int32_t, q2, status)
    if (status /= RM_OK .or. q1 /= q2) call fail('quantile equals quantile_sorted')
    call rm_mean(data, m, status)
    call rm_weighted_mean(data, weights, wm, status)
    if (status /= RM_OK .or. abs(m - wm) > 1.0e-14_c_double) call fail('weighted_mean with equal weights')
    scratch(1:5) = data
    call rm_median(scratch(1:5), fm, status)
    call rm_weighted_median(sorted, weights, wm, status)
    if (status /= RM_OK .or. fm /= 3.0_c_double .or. wm /= fm) call fail('weighted_median with equal weights')
    call rm_rank(orig, 0_c_int32_t, order, ranks, status)
    if (status /= RM_OK .or. any(ranks /= [4.0_c_double, 1.0_c_double, 3.0_c_double, &
                                           5.0_c_double, 2.0_c_double])) call fail('rank')
    call rm_spearman(data, sorted, scratch, r, status)
    if (status /= RM_OK) call fail('spearman status')
    call rm_pearson_test(data, data, 0_c_int32_t, test, status)
    if (status /= RM_OK .or. abs(test%statistic - 1.0_c_double) > 1.0e-12_c_double) call fail('pearson_test of x with x')
    table = [3_c_int64_t, 1_c_int64_t, 1_c_int64_t, 3_c_int64_t]
    call rm_fisher_exact(table, 0_c_int32_t, test, status)
    if (status /= RM_OK .or. test%p_value <= 0.0_c_double .or. test%p_value > 1.0_c_double) call fail('fisher_exact')
    call rm_fisher_odds_ratio_interval(table, 0.95_c_double, 0_c_int32_t, interval, status)
    if (status /= RM_OK .or. interval%lower >= interval%upper) call fail('fisher interval')
    replayed = replayed + 0
  end subroutine identities
end program test_replay
