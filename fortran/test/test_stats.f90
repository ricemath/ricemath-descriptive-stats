! Given tests/data/plain_api.tsv and t_tests.tsv, when statistics bindings run, then records agree.
! Given invalid shapes or options, when a binding runs, then it reports an error without stopping.
program test_stats
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan, ieee_value, ieee_quiet_nan
  use ricemath_stats
  implicit none
  character(len=512) :: dir
  integer :: env_status, failures = 0, replayed = 0
  integer :: seen(18) = 0
  dir = 'tests/data'
  call get_environment_variable('RICEMATH_DATA', value=dir, status=env_status)
  if (env_status /= 0) dir = 'tests/data'
  call replay_plain(trim(dir)//'/plain_api.tsv')
  call replay_t_tests(trim(dir)//'/t_tests.tsv')
  call rejected()
  if (any(seen == 0)) call fail('every task function must replay a reference row')
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' statistics rows, ', failures, ' failures'
  if (failures /= 0) error stop 1
contains
  subroutine fail(what)
    character(len=*), intent(in) :: what
    failures = failures + 1
    print '(2a)', 'FAIL: ', what
  end subroutine fail

  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function number

  ! Split only at separators outside brackets and parentheses of a Rust reference call.
  subroutine arguments(text, fields, count)
    character(len=*), intent(in) :: text
    character(len=*), intent(out) :: fields(:)
    integer, intent(out) :: count
    integer :: i, start, depth
    fields = ''
    start = 1
    depth = 0
    count = 0
    do i = 1, len_trim(text) + 1
      if (i <= len_trim(text)) then
        if (text(i:i) == '[' .or. text(i:i) == '(') depth = depth + 1
        if (text(i:i) == ']' .or. text(i:i) == ')') depth = depth - 1
      end if
      if (i > len_trim(text) .or. (text(i:i) == ',' .and. depth == 0)) then
        count = count + 1
        if (count > size(fields)) error stop 'too many reference arguments'
        fields(count) = adjustl(text(start:i-1))
        start = i + 1
      end if
    end do
  end subroutine arguments

  function array(text, which) result(v)
    character(len=*), intent(in) :: text
    integer, intent(in) :: which
    real(c_double), allocatable :: v(:)
    integer :: i, j, k, n, found
    found = 0
    do i = 1, len_trim(text)
      if (text(i:i) /= '[') cycle
      j = index(text(i+1:), ']') + i
      if (index(text(i+1:j-1), '[') /= 0) cycle
      found = found + 1
      if (found /= which) cycle
      n = 1
      do k = i+1, j-1
        if (text(k:k) == ',') n = n + 1
      end do
      allocate(v(n))
      read (text(i+1:j-1), *) v
      return
    end do
    allocate(v(0))
  end function array

  subroutine near(got, want, tol, what)
    real(c_double), intent(in) :: got, want, tol
    character(len=*), intent(in) :: what
    if (.not. (abs(got-want) <= tol*max(1.0_c_double, abs(want)))) call fail(what)
  end subroutine near

  subroutine field(got, text, key)
    real(c_double), intent(in) :: got
    character(len=*), intent(in) :: text, key
    integer :: i, j
    character(len=:), allocatable :: value
    i = index(text, key//': ')
    if (i == 0) error stop 'reference field absent'
    value = text(i+len(key)+2:)
    j = scan(value, ',}')
    if (j > 0) value = value(:j-1)
    if (index(value, 'Some(') == 1) value = value(6:len_trim(value)-1)
    call near(got, number(value), 1.0e-10_c_double, key)
  end subroutine field

  subroutine replay_plain(path)
    character(len=*), intent(in) :: path
    character(len=16000) :: line, a(8), expected, fname
    real(c_double), allocatable :: x(:), y(:), values(:)
    real(c_double) :: work(1000), scratch(2000), scalar
    integer(c_size_t) :: order(1000)
    integer(c_size_t), allocatable :: sizes(:)
    integer :: u, io, tab, start, count
    integer(c_int32_t) :: status
    type(rm_t_test_result) :: tt
    type(rm_anova_result) :: av
    type(rm_kruskal_wallis_result) :: kw
    type(rm_f_test_result) :: ft
    type(rm_levene_result) :: lv
    type(rm_bartlett_result) :: bt
    type(rm_sample_summary) :: ss
    type(rm_group_comparison) :: gc
    type(rm_paired_comparison) :: pc
    open(newunit=u, file=path, status='old', action='read')
    do
      read(u, '(a)', iostat=io) line
      if (io /= 0) exit
      start = index(line, '(')
      tab = index(line, achar(9))
      if (start == 0 .or. tab == 0) cycle
      fname = line(:start-1)
      expected = line(tab+1:)
      call arguments(line(start+1:tab-2), a, count)
      x = array(a(1), 1)
      y = array(a(2), 1)
      status = -1
      select case(trim(fname))
      case ('t_test_one_sample')
        seen(1) = seen(1) + 1
        call rm_t_test_one_sample(x, number(a(2)), number(a(3)), tt, status)
        if (status /= RM_OK) call fail('t_test_one_sample status')
        call field(tt%statistic, expected, 'statistic')
        call field(tt%df, expected, 'df')
        call field(tt%p_two_sided, expected, 'p_two_sided')
        call field(tt%p_less, expected, 'p_less')
        call field(tt%p_greater, expected, 'p_greater')
        call field(tt%estimate, expected, 'estimate')
        call field(tt%standard_error, expected, 'standard_error')
        call field(tt%ci_low, expected, 'ci_low')
        call field(tt%ci_high, expected, 'ci_high')
      case ('t_test_paired')
        seen(2) = seen(2) + 1
        call rm_t_test_paired(x, y, number(a(3)), tt, status)
        if (status /= RM_OK) call fail('t_test_paired status')
        call field(tt%statistic, expected, 'statistic')
        call field(tt%df, expected, 'df')
        call field(tt%p_two_sided, expected, 'p_two_sided')
        call field(tt%p_less, expected, 'p_less')
        call field(tt%p_greater, expected, 'p_greater')
        call field(tt%estimate, expected, 'estimate')
        call field(tt%standard_error, expected, 'standard_error')
        call field(tt%ci_low, expected, 'ci_low')
        call field(tt%ci_high, expected, 'ci_high')
      case ('t_test_two_sample')
        seen(3) = seen(3) + 1
        call rm_t_test_two_sample(x, y, merge(1_c_int32_t, 0_c_int32_t, trim(a(3)) == 'Variances::Welch'), number(a(4)), tt, status)
        if (status /= RM_OK) call fail('t_test_two_sample status')
        call field(tt%statistic, expected, 'statistic')
        call field(tt%df, expected, 'df')
        call field(tt%p_two_sided, expected, 'p_two_sided')
        call field(tt%p_less, expected, 'p_less')
        call field(tt%p_greater, expected, 'p_greater')
        call field(tt%estimate, expected, 'estimate')
        call field(tt%standard_error, expected, 'standard_error')
        call field(tt%ci_low, expected, 'ci_low')
        call field(tt%ci_high, expected, 'ci_high')
      case ('t_test_one_sample_from_summary')
        seen(4) = seen(4) + 1
        call rm_t_test_one_sample_from_summary(number(a(1)), number(a(2)), int(number(a(3)),c_size_t), number(a(4)), number(a(5)), tt, status)
        if (status /= RM_OK) call fail('t_test_one_sample_from_summary status')
        call field(tt%statistic, expected, 'statistic')
        call field(tt%df, expected, 'df')
        call field(tt%p_two_sided, expected, 'p_two_sided')
        call field(tt%p_less, expected, 'p_less')
        call field(tt%p_greater, expected, 'p_greater')
        call field(tt%estimate, expected, 'estimate')
        call field(tt%standard_error, expected, 'standard_error')
        call field(tt%ci_low, expected, 'ci_low')
        call field(tt%ci_high, expected, 'ci_high')
      case ('t_test_two_sample_from_summary')
        seen(5) = seen(5) + 1
        call rm_t_test_two_sample_from_summary(number(a(1)), number(a(2)), int(number(a(3)),c_size_t), number(a(4)), number(a(5)), int(number(a(6)),c_size_t), 0_c_int32_t, number(a(8)), tt, status)
        if (status /= RM_OK) call fail('t_test_two_sample_from_summary status')
        call field(tt%statistic, expected, 'statistic')
        call field(tt%df, expected, 'df')
        call field(tt%p_two_sided, expected, 'p_two_sided')
        call field(tt%p_less, expected, 'p_less')
        call field(tt%p_greater, expected, 'p_greater')
        call field(tt%estimate, expected, 'estimate')
        call field(tt%standard_error, expected, 'standard_error')
        call field(tt%ci_low, expected, 'ci_low')
        call field(tt%ci_high, expected, 'ci_high')
      case ('cohen_d')
        seen(6) = seen(6) + 1
        call rm_cohen_d(x, y, scalar, status)
        if (status /= RM_OK) call fail('cohen_d status')
        call near(scalar, number(expected(4:len_trim(expected)-1)), 1.0e-12_c_double, trim(fname))
      case ('hedges_g')
        seen(7) = seen(7) + 1
        call rm_hedges_g(x, y, scalar, status)
        if (status /= RM_OK) call fail('hedges_g status')
        call near(scalar, number(expected(4:len_trim(expected)-1)), 1.0e-12_c_double, trim(fname))
      case ('anova_one_way')
        seen(8) = seen(8) + 1
        y = array(a(1), 2)
        values = [x,y]
        sizes = int([size(x),size(y)],c_size_t)
        call rm_anova_one_way(values, sizes, av, status)
        if (status /= RM_OK) call fail('anova_one_way status')
        call field(av%ss_between, expected, 'ss_between')
        call field(av%ss_within, expected, 'ss_within')
        call field(av%ss_total, expected, 'ss_total')
        call field(av%df_between, expected, 'df_between')
        call field(av%df_within, expected, 'df_within')
        call field(av%ms_between, expected, 'ms_between')
        call field(av%ms_within, expected, 'ms_within')
        call field(av%f, expected, 'f')
        call field(av%p_value, expected, 'p_value')
        call field(av%eta_squared, expected, 'eta_squared')
        call field(av%omega_squared, expected, 'omega_squared')
      case ('anova_one_way_from_summary')
        seen(9) = seen(9) + 1
        call rm_anova_one_way_from_summary(int(x,c_size_t), y, array(a(3),1), av, status)
        if (status /= RM_OK) call fail('anova_one_way_from_summary status')
        call field(av%ss_between, expected, 'ss_between')
        call field(av%ss_within, expected, 'ss_within')
        call field(av%ss_total, expected, 'ss_total')
        call field(av%df_between, expected, 'df_between')
        call field(av%df_within, expected, 'df_within')
        call field(av%ms_between, expected, 'ms_between')
        call field(av%ms_within, expected, 'ms_within')
        call field(av%f, expected, 'f')
        call field(av%p_value, expected, 'p_value')
        call field(av%eta_squared, expected, 'eta_squared')
        call field(av%omega_squared, expected, 'omega_squared')
      case ('kruskal_wallis')
        seen(10) = seen(10) + 1
        y = array(a(1), 2)
        values = [x,y]
        sizes = int([size(x),size(y)],c_size_t)
        call rm_kruskal_wallis(values, sizes, scratch, order, kw, status)
        if (status /= RM_OK) call fail('kruskal_wallis status')
        call field(kw%h, expected, 'h')
        call field(kw%df, expected, 'df')
        call field(kw%p_value, expected, 'p_value')
        call field(kw%tie_correction, expected, 'tie_correction')
      case ('f_test_variances')
        seen(11) = seen(11) + 1
        call rm_f_test_variances(x, y, ft, status)
        if (status /= RM_OK) call fail('f_test_variances status')
        call field(ft%statistic, expected, 'statistic')
        call field(ft%df1, expected, 'df1')
        call field(ft%df2, expected, 'df2')
        call field(ft%p_less, expected, 'p_less')
        call field(ft%p_greater, expected, 'p_greater')
        call field(ft%p_two_sided, expected, 'p_two_sided')
      case ('levene')
        seen(12) = seen(12) + 1
        y = array(a(1), 2)
        values = [x,y]
        sizes = int([size(x),size(y)],c_size_t)
        call rm_levene(values, sizes, 1_c_int32_t, 0.0_c_double, work, lv, status)
        if (status /= RM_OK) call fail('levene status')
        call field(lv%statistic, expected, 'statistic')
        call field(lv%df1, expected, 'df1')
        call field(lv%df2, expected, 'df2')
        call field(lv%p, expected, 'p')
      case ('brown_forsythe')
        seen(13) = seen(13) + 1
        y = array(a(1), 2)
        values = [x,y]
        sizes = int([size(x),size(y)],c_size_t)
        call rm_brown_forsythe(values, sizes, work, lv, status)
        if (status /= RM_OK) call fail('brown_forsythe status')
        call field(lv%statistic, expected, 'statistic')
        call field(lv%df1, expected, 'df1')
        call field(lv%df2, expected, 'df2')
        call field(lv%p, expected, 'p')
      case ('bartlett')
        seen(14) = seen(14) + 1
        y = array(a(1), 2)
        values = [x,y]
        sizes = int([size(x),size(y)],c_size_t)
        call rm_bartlett(values, sizes, bt, status)
        if (status /= RM_OK) call fail('bartlett status')
        call field(bt%statistic, expected, 'statistic')
        call field(bt%df, expected, 'df')
        call field(bt%p, expected, 'p')
      case ('bartlett_from_summary')
        seen(15) = seen(15) + 1
        call rm_bartlett_from_summary(int(x,c_size_t), y, bt, status)
        if (status /= RM_OK) call fail('bartlett_from_summary status')
        call field(bt%statistic, expected, 'statistic')
        call field(bt%df, expected, 'df')
        call field(bt%p, expected, 'p')
      case ('describe_sample')
        seen(16) = seen(16) + 1
        call rm_describe_sample(x, number(a(2)), work, ss, status)
        if (status /= RM_OK) call fail('describe_sample status')
        call field(real(ss%count,c_double), expected, 'count')
        call field(ss%mean, expected, 'mean')
        call field(ss%variance, expected, 'variance')
        call field(ss%std_dev, expected, 'std_dev')
        call field(ss%std_error, expected, 'std_error')
        call field(ss%mean_low, expected, 'mean_low')
        call field(ss%mean_high, expected, 'mean_high')
        call field(ss%smallest, expected, 'smallest')
        call field(ss%q1, expected, 'q1')
        call field(ss%median, expected, 'median')
        call field(ss%q3, expected, 'q3')
        call field(ss%largest, expected, 'largest')
        call field(ss%iqr, expected, 'iqr')
        call field(ss%skewness, expected, 'skewness')
        call field(ss%kurtosis, expected, 'kurtosis')
      case ('compare_two_groups')
        seen(17) = seen(17) + 1
        call rm_compare_two_groups(x, y, number(a(3)), gc, status)
        if (status /= RM_OK) call fail('compare_two_groups status')
        call field(real(gc%count_x,c_double), expected, 'count_x')
        call field(real(gc%count_y,c_double), expected, 'count_y')
        call field(gc%mean_x, expected, 'mean_x')
        call field(gc%mean_y, expected, 'mean_y')
        call field(gc%difference, expected, 'difference')
        call field(gc%t, expected, 't')
        call field(gc%df, expected, 'df')
        call field(gc%p_two_sided, expected, 'p_two_sided')
        call field(gc%difference_low, expected, 'difference_low')
        call field(gc%difference_high, expected, 'difference_high')
        call field(gc%cohen_d, expected, 'cohen_d')
        call field(gc%hedges_g, expected, 'hedges_g')
        call field(gc%g_low, expected, 'g_low')
        call field(gc%g_high, expected, 'g_high')
      case ('compare_paired')
        seen(18) = seen(18) + 1
        call rm_compare_paired(x, y, number(a(3)), pc, status)
        if (status /= RM_OK) call fail('compare_paired status')
        call field(real(pc%count,c_double), expected, 'count')
        call field(pc%mean_difference, expected, 'mean_difference')
        call field(pc%sd_difference, expected, 'sd_difference')
        call field(pc%t, expected, 't')
        call field(pc%df, expected, 'df')
        call field(pc%p_two_sided, expected, 'p_two_sided')
        call field(pc%difference_low, expected, 'difference_low')
        call field(pc%difference_high, expected, 'difference_high')
        call field(pc%effect_dz, expected, 'effect_dz')
        call field(pc%dz_low, expected, 'dz_low')
        call field(pc%dz_high, expected, 'dz_high')
      case default
        cycle
      end select
      replayed = replayed + 1
    end do
    close(u)
  end subroutine replay_plain
