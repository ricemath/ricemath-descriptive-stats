! Replays the reference files tests/data/autocorr.tsv, histogram.tsv and regression.tsv for the
! series, histogram, kernel and regression functions of this package, and checks that a rejected
! input gives an error. Pass the data folder in RICEMATH_DATA (default tests/data).
program test_functions
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none

  type :: text_t
    character(len=:), allocatable :: s
  end type text_t

  integer :: failures = 0, replayed = 0
  character(len=512) :: dir
  integer :: status

  dir = 'tests/data'
  call get_environment_variable('RICEMATH_DATA', status=status, value=dir)
  if (status /= 0) dir = 'tests/data'
  call replay_autocorr(trim(dir)//'/autocorr.tsv')
  call replay_histogram(trim(dir)//'/histogram.tsv')
  call replay_regression(trim(dir)//'/regression.tsv')
  call rejected_inputs()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' reference rows, ', failures, ' failures'
  if (replayed < 400) then
    print '(a)', 'FAIL: too few reference rows were replayed'
    failures = failures + 1
  end if
  if (failures > 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(2a)', 'FAIL: ', text
  end subroutine fail

  subroutine get_line(u, line, ios)
    integer, intent(in) :: u
    character(len=:), allocatable, intent(out) :: line
    integer, intent(out) :: ios
    character(len=4096) :: buf
    integer :: sz
    line = ''
    do
      sz = 0
      read (u, '(a)', advance='no', iostat=ios, size=sz) buf
      line = line//buf(1:sz)
      if (ios /= 0) exit
    end do
    if (is_iostat_eor(ios)) ios = 0
  end subroutine get_line

  ! Split text at a separator character.
  subroutine split(line, sep, parts)
    character(len=*), intent(in) :: line
    character(len=1), intent(in) :: sep
    type(text_t), allocatable, intent(out) :: parts(:)
    integer :: i, n, start, k
    n = 1
    do i = 1, len(line)
      if (line(i:i) == sep) n = n + 1
    end do
    allocate (parts(n))
    k = 0
    start = 1
    do i = 1, len(line) + 1
      if (i > len(line) .or. line(min(i, len(line)):min(i, len(line))) == sep) then
        if (i <= len(line) .or. .true.) then
          k = k + 1
          if (i > start) then
            parts(k)%s = line(start:i - 1)
          else
            parts(k)%s = ''
          end if
          start = i + 1
        end if
      end if
    end do
  end subroutine split

  subroutine reals(text, v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: v(:)
    type(text_t), allocatable :: p(:)
    integer :: i
    if (text == '-' .or. len(text) == 0) then
      allocate (v(0))
      return
    end if
    call split(text, ',', p)
    allocate (v(size(p)))
    do i = 1, size(p)
      read (p(i)%s, *) v(i)
    end do
  end subroutine reals

  ! The value of key=value in a list separated by semicolons.
  function key_value(aux, key) result(val)
    character(len=*), intent(in) :: aux, key
    character(len=:), allocatable :: val
    type(text_t), allocatable :: p(:)
    integer :: i, n
    val = ''
    call split(aux, ';', p)
    n = len(key)
    do i = 1, size(p)
      if (len(p(i)%s) > n) then
        if (p(i)%s(1:n + 1) == key//'=') val = p(i)%s(n + 2:)
      end if
    end do
  end function key_value

  function number(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    read (text, *) x
  end function number

  subroutine check_close(got, want, rel, what)
    real(c_double), intent(in) :: got(:), want(:)
    real(c_double), intent(in) :: rel
    character(len=*), intent(in) :: what
    integer :: i
    if (size(got) /= size(want)) then
      call fail(what//': length differs')
      return
    end if
    do i = 1, size(got)
      if (abs(got(i) - want(i)) > rel*max(abs(want(i)), 1.0_c_double)) then
        call fail(what//': value differs')
        print '(a,i0,2es24.16)', '  at ', i, got(i), want(i)
        return
      end if
    end do
  end subroutine check_close

  subroutine replay_autocorr(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line
    type(text_t), allocatable :: f(:)
    real(c_double), allocatable :: data(:), want(:), out(:)
    real(c_double) :: res
    integer :: u, ios, lag
    integer(c_int32_t) :: st
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open '//path)
      return
    end if
    do
      call get_line(u, line, ios)
      if (ios /= 0) exit
      if (len(line) == 0) cycle
      if (line(1:1) == '#') cycle
      call split(line, achar(9), f)
      call reals(f(2)%s, data)
      call reals(f(4)%s, want)
      read (f(3)%s(9:), *) lag
      if (f(1)%s == 'ljung_box') then
        call rm_ljung_box(data, int(lag, c_size_t), res, st)
        call check_status(st, 'ljung_box')
        call check_close([res], want, 1.0e-12_c_double, 'ljung_box')
      else
        allocate (out(lag + 1))
        select case (f(1)%s)
        case ('autocovariance_biased')
          call rm_autocovariance_biased(data, int(lag, c_size_t), out, st)
        case ('autocovariance_unbiased')
          call rm_autocovariance_unbiased(data, int(lag, c_size_t), out, st)
        case ('autocorrelation_biased')
          call rm_autocorrelation_biased(data, int(lag, c_size_t), out, st)
        case ('autocorrelation_unbiased')
          call rm_autocorrelation_unbiased(data, int(lag, c_size_t), out, st)
        case default
          call fail('unknown function '//f(1)%s)
          st = -1
        end select
        call check_status(st, f(1)%s)
        call check_close(out, want, 1.0e-12_c_double, f(1)%s)
        deallocate (out)
      end if
      replayed = replayed + 1
    end do
    close (u)
  end subroutine replay_autocorr

  subroutine check_status(st, what)
    integer(c_int32_t), intent(in) :: st
    character(len=*), intent(in) :: what
    if (st /= RM_OK) call fail(what//': unexpected status')
  end subroutine check_status

  subroutine replay_histogram(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line
    type(text_t), allocatable :: f(:)
    real(c_double), allocatable :: data(:), edges(:), weights(:), want(:), dens(:), sums(:), got(:)
    integer(c_size_t), allocatable :: counts(:)
    integer(c_size_t) :: inside(1), bins
    real(c_double) :: res, lo, hi
    integer :: u, ios, nb
    integer(c_int32_t) :: st
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open '//path)
      return
    end if
    do
      call get_line(u, line, ios)
      if (ios /= 0) exit
      if (len(line) == 0) cycle
      if (line(1:1) == '#') cycle
      call split(line, achar(9), f)
      call reals(f(2)%s, data)
      call reals(f(4)%s, want)
      call reals(key_value(f(3)%s, 'edges'), edges)
      call reals(key_value(f(3)%s, 'weights'), weights)
      select case (f(1)%s)
      case ('histogram_counts')
        nb = size(edges) - 1
        allocate (counts(nb), dens(nb))
        call rm_histogram_counts(data, edges, counts, inside, st)
        call check_status(st, f(1)%s)
        call check_close([real(counts, c_double), real(inside(1), c_double)], want, 0.0_c_double, f(1)%s)
        deallocate (counts, dens)
      case ('histogram_density')
        nb = size(edges) - 1
        allocate (counts(nb), dens(nb))
        call rm_histogram_density(data, edges, counts, dens, st)
        call check_status(st, f(1)%s)
        call check_close(dens, want, 1.0e-12_c_double, f(1)%s)
        deallocate (counts, dens)
      case ('histogram_equal_counts', 'histogram_equal_density')
        lo = number(key_value(f(3)%s, 'lo'))
        hi = number(key_value(f(3)%s, 'hi'))
        bins = int(number(key_value(f(3)%s, 'bins')), c_size_t)
        allocate (counts(bins), dens(bins))
        if (f(1)%s == 'histogram_equal_counts') then
          call rm_histogram_equal_counts(data, lo, hi, bins, counts, inside, st)
          call check_status(st, f(1)%s)
          call check_close([real(counts, c_double), real(inside(1), c_double)], want, 0.0_c_double, f(1)%s)
        else
          call rm_histogram_equal_density(data, lo, hi, bins, counts, dens, st)
          call check_status(st, f(1)%s)
          call check_close(dens, want, 1.0e-12_c_double, f(1)%s)
        end if
        deallocate (counts, dens)
      case ('histogram_weighted')
        nb = size(edges) - 1
        allocate (sums(nb))
        call rm_histogram_weighted(data, weights, edges, sums, res, st)
        call check_status(st, f(1)%s)
        call check_close([sums, res], want, 1.0e-12_c_double, f(1)%s)
        deallocate (sums)
      case ('histogram_weighted_density')
        nb = size(edges) - 1
        allocate (dens(nb))
        call rm_histogram_weighted_density(data, weights, edges, dens, st)
        call check_status(st, f(1)%s)
        call check_close(dens, want, 1.0e-12_c_double, f(1)%s)
        deallocate (dens)
      case ('bin_width_sturges')
        call rm_bin_width_sturges(data, res, st)
        call check_status(st, f(1)%s)
        call check_close([res], want, 1.0e-12_c_double, f(1)%s)
      case ('bin_width_scott')
        call rm_bin_width_scott(data, res, st)
        call check_status(st, f(1)%s)
        call check_close([res], want, 1.0e-12_c_double, f(1)%s)
      case ('bin_width_freedman_diaconis')
        call rm_bin_width_freedman_diaconis(data, res, st)
        call check_status(st, f(1)%s)
        call check_close([res], want, 1.0e-12_c_double, f(1)%s)
      case ('bandwidth_scott')
        call rm_bandwidth_scott(data, res, st)
        call check_status(st, f(1)%s)
        call check_close([res], want, 1.0e-12_c_double, f(1)%s)
      case ('bandwidth_silverman')
        call rm_bandwidth_silverman(data, res, st)
        call check_status(st, f(1)%s)
        call check_close([res], want, 1.0e-12_c_double, f(1)%s)
      case ('kde_gaussian', 'kde_gaussian_cdf')
        lo = number(key_value(f(3)%s, 'bandwidth'))
        hi = number(key_value(f(3)%s, 'at'))
        if (f(1)%s == 'kde_gaussian') then
          call rm_kde_gaussian(data, lo, hi, res, st)
        else
          call rm_kde_gaussian_cdf(data, lo, hi, res, st)
        end if
        call check_status(st, f(1)%s)
        got = [res]
        call check_close(got, want, 1.0e-12_c_double, f(1)%s)
      case default
        call fail('unknown function '//f(1)%s)
      end select
      replayed = replayed + 1
    end do
    close (u)
  end subroutine replay_histogram

  function error_kind_of(name) result(kind_code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: kind_code
    kind_code = RM_OK
    if (len(name) >= 12) then
      if (name(1:12) == 'InvalidInput') kind_code = RM_INVALID_INPUT
    end if
    if (name == 'NoValue') kind_code = RM_NO_VALUE
  end function error_kind_of

  subroutine replay_regression(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line
    type(text_t), allocatable :: f(:), o(:), c(:), d(:)
    real(c_double), allocatable :: x(:), y(:), aux(:), design(:), work(:), coef(:), se(:), got(:)
    real(c_double), parameter :: eps = 2.0_c_double**(-52)
    type(rm_line_fit) :: lf
    type(rm_origin_fit) :: of
    type(rm_band) :: bd
    type(rm_fit_summary) :: fs
    type(rm_theil_sen_fit) :: ts
    integer :: u, ios, i, p, bar
    integer(c_int32_t) :: st
    real(c_double) :: want, scale, k
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open '//path)
      return
    end if
    do
      call get_line(u, line, ios)
      if (ios /= 0) exit
      if (len(line) == 0) cycle
      if (line(1:1) == '#') cycle
      call split(line, achar(9), f)
      if (f(1)%s == 'fit_work_len' .or. f(1)%s == 'theil_sen_work_len') cycle
      call reals(f(2)%s, x)
      call reals(f(3)%s, y)
      bar = index(f(4)%s, '|')
      if (bar > 0) then
        call reals(f(4)%s(bar + 1:), design)
        call reals(f(4)%s(1:bar - 1), aux)
      else
        call reals(f(4)%s, aux)
      end if
      st = RM_OK
      select case (f(1)%s)
      case ('linear_fit')
        call rm_linear_fit(x, y, lf, st)
        got = [lf%slope, lf%intercept, lf%slope_se, lf%intercept_se, lf%covariance, &
               lf%r_squared, lf%residual_sd, lf%t_slope, lf%p_slope, lf%df]
      case ('linear_fit_weighted')
        call rm_linear_fit_weighted(x, y, aux, lf, st)
        got = [lf%slope, lf%intercept, lf%slope_se, lf%intercept_se, lf%covariance, &
               lf%r_squared, lf%residual_sd, lf%t_slope, lf%p_slope, lf%df]
      case ('linear_fit_origin')
        call rm_linear_fit_origin(x, y, of, st)
        got = [of%slope, of%slope_se, of%r_squared, of%residual_sd, of%t_slope, of%p_slope, of%df]
      case ('linear_band')
        call rm_linear_band(x, y, aux(1), aux(2), bd, st)
        got = [bd%estimate, bd%conf_lower, bd%conf_upper, bd%pred_lower, bd%pred_upper]
      case ('poly_fit')
        p = int(aux(1)) + 1
        allocate (work(rm_fit_work_len(size(x), p)), coef(p), se(p))
        call rm_poly_fit(x, y, int(aux(1), c_size_t), aux(2), work, coef, se, fs, st)
        got = [coef, se, fs%r_squared, fs%residual_sd, fs%df]
        deallocate (work, coef, se)
      case ('multi_fit')
        p = int(aux(1))
        allocate (work(rm_fit_work_len(size(y), p)), coef(p), se(p))
        call rm_multi_fit(design, int(p, c_size_t), y, work, coef, se, fs, st)
        got = [coef, se, fs%r_squared, fs%residual_sd, fs%df]
        deallocate (work, coef, se)
      case ('theil_sen')
        allocate (work(rm_theil_sen_work_len(size(x))))
        call rm_theil_sen(x, y, aux(1), work, ts, st)
        got = [ts%slope, ts%intercept, ts%slope_lower, ts%slope_upper]
        deallocate (work)
      case default
        call fail('unknown function '//f(1)%s)
        cycle
      end select
      if (f(5)%s /= '-') then
        if (st == RM_OK .or. rm_error_kind(st) /= error_kind_of(f(5)%s)) then
          call fail(f(1)%s//': expected error '//f(5)%s)
        end if
      else
        call check_status(st, f(1)%s)
        call split(f(6)%s, ';', o)
        if (size(o) /= size(got)) call fail(f(1)%s//': number of outputs differs')
        do i = 1, min(size(o), size(got))
          call split(o(i)%s, ':', c)
          want = number(c(2)%s)
          scale = number(c(3)%s)
          k = number(c(4)%s)
          if (abs(got(i) - want) > k*eps*scale) then
            call fail(f(1)%s//': output '//c(1)%s//' differs')
            print '(a,2es24.16)', '  got, want ', got(i), want
          end if
        end do
      end if
      replayed = replayed + 1
    end do
    close (u)
    if (.false.) print *, d
  end subroutine replay_regression

  ! One invalid input for the functions that take a limited argument.
  subroutine rejected_inputs()
    real(c_double) :: a(3), res, out(3)
    real(c_double) :: e(3), w(2)
    integer(c_size_t) :: counts(2), inside(1)
    integer(c_int32_t) :: st
    type(rm_error_detail) :: detail
    type(rm_line_fit) :: lf
    a = [1.0_c_double, 2.0_c_double, 4.0_c_double]
    e = [2.0_c_double, 1.0_c_double, 0.0_c_double]
    call rm_histogram_counts(a, e, counts, inside, st)
    if (rm_error_kind(st) /= RM_INVALID_INPUT) call fail('histogram_counts: edges that fall must be rejected')
    call rm_kde_gaussian(a, -1.0_c_double, 1.0_c_double, res, st, detail)
    if (rm_error_kind(st) /= RM_INVALID_INPUT) call fail('kde_gaussian: negative bandwidth must be rejected')
    call rm_autocorrelation_biased(a, 7_c_size_t, out, st)
    if (st == RM_OK) call fail('autocorrelation_biased: a lag past the data must be rejected')
    call rm_ljung_box(a, 9_c_size_t, res, st)
    if (st == RM_OK) call fail('ljung_box: a lag past the data must be rejected')
    call rm_bin_width_sturges(a(1:0), res, st)
    if (st == RM_OK) call fail('bin_width_sturges: empty data must be rejected')
    w = 1.0_c_double
    call rm_linear_fit(a(1:2), a(1:3), lf, st)
    if (rm_error_kind(st) /= RM_INVALID_INPUT) call fail('linear_fit: unequal lengths must be rejected')
    replayed = replayed + 1
  end subroutine rejected_inputs
end program test_functions
