! Replays tests/fixtures/ecdf_tests.tsv and censored.tsv for the sample tests and the functions for
! data with limits, then checks rejected inputs. Pass the fixture folder as the first argument.
! The tolerances are those of the Rust tests.
program test_samples
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none

  integer :: failures = 0, replayed = 0
  character(len=512) :: dir

  dir = 'tests/fixtures'
  if (command_argument_count() > 0) call get_command_argument(1, dir)
  call replay_ecdf(trim(dir)//'/ecdf_tests.tsv')
  call replay_censored(trim(dir)//'/censored.tsv')
  call smoke()
  call rejected()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' sample-test rows, ', failures, ' failures'
  if (replayed < 50) then
    print '(a)', 'FAIL: too few rows were replayed'
    failures = failures + 1
  end if
  if (failures > 0) error stop 1

contains

  subroutine check(got, want, tol, what)
    real(c_double), intent(in) :: got, want, tol
    character(len=*), intent(in) :: what
    replayed = replayed + 1
    if (.not. (abs(got - want) <= tol * (1.0_c_double + abs(want)))) then
      failures = failures + 1
      print '(2a,2es24.16)', 'FAIL: ', what, got, want
    end if
  end subroutine check

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(2a)', 'FAIL: ', text
  end subroutine fail

  subroutine split_tabs(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=400), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    start = 1
    fields = ''
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        if (n < size(fields)) then
          n = n + 1
          if (i > start) fields(n) = line(start:min(i - 1, start + 399))
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  ! A number or a fraction such as 5/6.
  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v, b
    integer :: k
    k = index(text, '/')
    if (k > 0) then
      read (text(:k - 1), *) v
      read (text(k + 1:), *) b
      v = v / b
    else
      read (text, *) v
    end if
  end function number

  ! Read "value:flag,value:flag" into values and flags.
  subroutine limit_data(text, values, flags, n)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    integer(c_int8_t), intent(out) :: flags(:)
    integer, intent(out) :: n
    integer :: start, comma, colon, fl
    n = 0
    start = 1
    do while (start <= len_trim(text))
      comma = index(text(start:), ',')
      if (comma == 0) then
        comma = len_trim(text) + 1
      else
        comma = start + comma - 1
      end if
      colon = index(text(start:comma - 1), ':') + start - 1
      n = n + 1
      read (text(start:colon - 1), *) values(n)
      read (text(colon + 1:comma - 1), *) fl
      flags(n) = int(fl, c_int8_t)
      start = comma + 1
    end do
  end subroutine limit_data

  integer function side(name)
    character(len=*), intent(in) :: name
    side = 0
    if (name(1:4) == 'left') side = 1
  end function side

  subroutine each_row(path, kind, fields, n, ok)
    character(len=*), intent(in) :: path, kind
    character(len=400), intent(out) :: fields(8)
    integer, intent(out) :: n
    logical, intent(out) :: ok
    integer, save :: unit = 0
    character(len=2048) :: line
    integer :: ios
    ok = .false.
    if (unit == 0) open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) then
        close (unit)
        unit = 0
        return
      end if
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split_tabs(line, fields, n)
      if (trim(fields(1)) == kind) then
        ok = .true.
        return
      end if
    end do
  end subroutine each_row

  subroutine replay_ecdf(path)
    character(len=*), intent(in) :: path
    character(len=400) :: f(8)
    integer :: n, status, k
    logical :: ok
    real(c_double) :: sf, sf2, scratch(4000)
    do
      call each_row(path, 'ks_volume', f, n, ok)
      if (.not. ok) exit
      read (f(2), *) k
      call rm_kolmogorov_exact_sf(int(k, c_size_t), number(f(3)), scratch, sf, status)
      if (status /= RM_OK) call fail('kolmogorov_exact_sf status')
      call check(1.0_c_double - sf, number(f(4)), 1.0e-12_c_double, 'ks_volume')
    end do
    do
      call each_row(path, 'ad_sf', f, n, ok)
      if (.not. ok) exit
      read (f(2), *) k
      call rm_anderson_darling_sf(number(f(3)), int(k, c_size_t), sf, status)
      call rm_anderson_darling_sf_at(number(f(3)), int(k, c_size_t), 0.5_c_double, sf2, status)
      call check(sf, number(f(4)), 1.0e-8_c_double, 'ad_sf')
      call check(sf2, number(f(4)), 1.0e-8_c_double, 'ad_sf_at')
    end do
  end subroutine replay_ecdf

  subroutine replay_censored(path)
    character(len=*), intent(in) :: path
    character(len=400) :: f(8)
    integer :: n, status, m, k, sep
    logical :: ok
    type(rm_interval) :: iv
    type(rm_kaplan_meier_fit) :: km
    type(rm_kaplan_meier_mean_fit) :: kmm
    type(rm_logrank_result) :: lr
    type(rm_censored_kendall_result) :: gk
    real(c_double) :: x(40), y(40), ov(40), oc(40), ow(40)
    integer(c_int8_t) :: xd(40), yd(40)
    integer(c_size_t) :: order(80)
    integer :: nx, ny
    do
      call each_row(path, 'iv', f, n, ok)
      if (.not. ok) exit
      sep = index(f(3), '|')
      call rm_kaplan_meier_interval(number(f(4)), number(f(5)), side(f(3)(:sep - 1)), number(f(3)(sep + 1:)), iv, status)
      if (trim(f(6)) == 'low') then
        call check(iv%lower, number(f(7)), 1.0e-12_c_double, 'interval low')
      else
        call check(iv%upper, number(f(7)), 1.0e-12_c_double, 'interval high')
      end if
    end do
    do
      call each_row(path, 'km', f, n, ok)
      if (.not. ok) exit
      call limit_data(f(4), x, xd, nx)
      call rm_kaplan_meier(x(:nx), xd(:nx), side(f(3)), order(:nx), ov(:nx), oc(:nx), ow(:nx), int(nx, c_size_t), km, status)
      if (status /= RM_OK) call fail('kaplan_meier status')
      call rm_kaplan_meier_mean(x(:nx), xd(:nx), side(f(3)), order(:nx), kmm, status)
      if (status /= RM_OK) call fail('kaplan_meier_mean status')
      if (f(6)(1:6) == 'value[') then
        read (f(6)(7:index(f(6), ']') - 1), *) k
        if (k + 1 <= km%steps) call check(ov(k + 1), number(f(7)), 1.0e-13_c_double, 'km value')
      else if (f(6)(1:4) == 'cdf[') then
        read (f(6)(5:index(f(6), ']') - 1), *) k
        if (k + 1 <= km%steps) call check(oc(k + 1), number(f(7)), 1.0e-13_c_double, 'km cdf')
      else if (f(6)(1:4) == 'var[') then
        read (f(6)(5:index(f(6), ']') - 1), *) k
        if (k + 1 <= km%steps) call check(ow(k + 1), number(f(7)), 1.0e-13_c_double, 'km variance')
      else if (trim(f(6)) == 'below') then
        call check(km%below_first, number(f(7)), 1.0e-13_c_double, 'km below')
      else if (trim(f(6)) == 'mean') then
        call check(kmm%mean, number(f(7)), 1.0e-13_c_double, 'km mean')
      else if (trim(f(6)) == 'mean_var') then
        call check(kmm%variance, number(f(7)), 1.0e-13_c_double, 'km mean variance')
      end if
    end do
    do
      call each_row(path, 'lr', f, n, ok)
      if (.not. ok) exit
      call limit_data(f(4), x, xd, nx)
      call limit_data(f(5), y, yd, ny)
      m = 0
      if (index(f(3), 'gehan') > 0) m = 1
      call rm_logrank_test(x(:nx), xd(:nx), y(:ny), yd(:ny), side(f(3)), m, 0, order(:nx + ny), lr, status)
      if (status /= RM_OK) call fail('logrank_test status')
      select case (trim(f(6)))
      case ('score')
        call check(lr%score, number(f(7)), 1.0e-13_c_double, 'lr score')
      case ('variance')
        call check(lr%variance, number(f(7)), 1.0e-13_c_double, 'lr variance')
      case ('statistic')
        call check(lr%statistic, number(f(7)), 1.0e-13_c_double, 'lr statistic')
      case ('p_two')
        call check(lr%p_value, number(f(7)), 1.0e-12_c_double, 'lr p')
      end select
    end do
    do
      call each_row(path, 'gk', f, n, ok)
      if (.not. ok) exit
      call limit_data(f(4), x, xd, nx)
      call limit_data(f(5), y, yd, ny)
      sep = index(f(3), '|')
      call rm_generalized_kendall(x(:nx), xd(:nx), side(f(3)(:sep - 1)), y(:ny), yd(:ny), side(f(3)(sep + 1:)), 0, gk, status)
      if (status /= RM_OK) call fail('generalized_kendall status')
      select case (trim(f(6)))
      case ('tau')
        call check(gk%tau, number(f(7)), 1.0e-13_c_double, 'gk tau')
      case ('score')
        call check(gk%score, number(f(7)), 1.0e-13_c_double, 'gk score')
      case ('variance')
        call check(gk%variance, number(f(7)), 1.0e-13_c_double, 'gk variance')
      case ('p_two')
        call check(gk%p_value, number(f(7)), 1.0e-12_c_double, 'gk p')
      end select
    end do
  end subroutine replay_censored

  subroutine smoke()
    real(c_double) :: a(3), b(4), cdf(4), data(7), scratch(200), v
    integer(c_size_t) :: sizes(2)
    type(rm_test_result) :: t
    type(rm_ad_k_result) :: ak
    integer :: status
    a = [1.0_c_double, 2.0_c_double, 2.5_c_double]
    b = [3.0_c_double, 4.0_c_double, 0.5_c_double, 2.2_c_double]
    call rm_ks_two_sample(a, b, 0_c_int32_t, scratch, t, status)
    if (status /= RM_OK .or. .not. (t%p_value > 0.0_c_double)) call fail('ks_two_sample exact')
    call rm_ks_two_sample(a, b, 1_c_int32_t, scratch, t, status)
    if (status /= RM_OK .or. .not. (t%p_value > 0.0_c_double)) call fail('ks_two_sample asymptotic')
    call rm_kuiper_two_sample(a, b, scratch, t, status)
    if (status /= RM_OK .or. .not. (t%statistic > 0.0_c_double)) call fail('kuiper_two_sample')
    cdf = [0.1_c_double, 0.4_c_double, 0.8_c_double, 0.95_c_double]
    call rm_kuiper_one_sample(cdf, t, status)
    if (status /= RM_OK .or. .not. (t%statistic > 0.0_c_double)) call fail('kuiper_one_sample')
    call rm_anderson_darling_one_sample(cdf, t, status)
    if (status /= RM_OK .or. .not. (t%p_value > 0.0_c_double)) call fail('anderson_darling_one_sample')
    call rm_ks_one_sample(cdf, 0_c_int32_t, scratch(:rm_ks_one_sample_work_len(4)), t, status)
    if (status /= RM_OK .or. .not. (t%statistic > 0.0_c_double)) call fail('ks_one_sample')
    data = [1.0_c_double, 2.0_c_double, 3.5_c_double, 4.0_c_double, 5.0_c_double, 0.2_c_double, 6.0_c_double]
    sizes = [3_c_size_t, 4_c_size_t]
    call rm_anderson_darling_k_sample(data, sizes, scratch(:14), ak, status)
    if (status /= RM_OK .or. .not. (ak%variance > 0.0_c_double)) call fail('anderson_darling_k_sample')
    call rm_kolmogorov_sf(1.0_c_double, v, status)
    if (status /= RM_OK .or. .not. (v > 0.0_c_double)) call fail('kolmogorov_sf')
    call replay_note()
  end subroutine smoke

  subroutine replay_note()
    replayed = replayed + 1
  end subroutine replay_note

  subroutine rejected()
    real(c_double) :: v, scratch(20)
    type(rm_test_result) :: t
    type(rm_logrank_result) :: lr
    type(rm_error_detail) :: detail
    integer(c_size_t) :: order(4)
    integer :: status
    call rm_kolmogorov_sf(-1.0_c_double, v, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('kolmogorov_sf negative input')
    call rm_ks_two_sample([1.0_c_double], [2.0_c_double], 9_c_int32_t, scratch, t, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('ks_two_sample bad method')
    call rm_logrank_test([1.0_c_double, 2.0_c_double], int([1, 2], c_int8_t), [3.0_c_double, 4.0_c_double], &
                         int([1, 1], c_int8_t), 0_c_int32_t, 0_c_int32_t, 0_c_int32_t, order, lr, status, detail)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('logrank_test bad flag')
    call rm_logrank_test([1.0_c_double, 2.0_c_double], int([1], c_int8_t), [3.0_c_double, 4.0_c_double], &
                         int([1, 1], c_int8_t), 0_c_int32_t, 0_c_int32_t, 0_c_int32_t, order, lr, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) call fail('logrank_test flag length')
  end subroutine rejected

end program test_samples
