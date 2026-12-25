! Replays tests/fixtures/categorical.tsv and tests/fixtures/p_adjust_cases.tsv for the count tests and
! the p-value adjustments, with the tolerances of the Rust tests, then checks rejected inputs.
! Pass the fixture folder as the first argument (default tests/fixtures).
program test_counts
  use, intrinsic :: iso_c_binding
  use ricemath_stats_types
  use ricemath_stats_counts
  implicit none

  integer :: failures = 0, replayed = 0
  character(len=512) :: dir
  real(c_double) :: plist(100)
  integer :: np = 0
  character(len=700) :: plist_text(300)
  integer :: plist_id(300), n_lists = 0

  dir = 'tests/fixtures'
  if (command_argument_count() > 0) call get_command_argument(1, dir)
  call replay_categorical(trim(dir)//'/categorical.tsv')
  call replay_p_adjust(trim(dir)//'/p_adjust_cases.tsv')
  call rejected_inputs()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' count rows, ', failures, ' failures'
  if (replayed < 200) then
    print '(a)', 'FAIL: too few rows were replayed'
    failures = failures + 1
  end if
  if (failures > 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(2a)', 'FAIL: ', text
  end subroutine fail

  subroutine check(got, want, tol, what)
    real(c_double), intent(in) :: got, want, tol
    character(len=*), intent(in) :: what
    if (abs(got - want) > tol * abs(want) + 1.0d-300) call fail(what)
  end subroutine check

  ! Replace commas and semicolons with spaces, so that a list-directed read splits the text.
  function spaced(text) result(r)
    character(len=*), intent(in) :: text
    character(len=len(text)) :: r
    integer :: i
    r = text
    do i = 1, len(text)
      if (r(i:i) == ',' .or. r(i:i) == ';') r(i:i) = ' '
    end do
  end function spaced

  subroutine tab_fields(line, f, n)
    character(len=*), intent(in) :: line
    character(len=700), intent(out) :: f(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    start = 1
    f = ''
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        n = n + 1
        if (n <= size(f) .and. i > start) f(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine tab_fields

  subroutine replay_categorical(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    character(len=700) :: f(8)
    integer(c_int64_t) :: t(400)
    real(c_double) :: e(100), s, df, p, me, v
    integer :: unit, ios, n, nr, nc, k, par, semi
    integer(c_int32_t) :: status
    type(rm_categorical) :: r
    type(rm_test_result) :: m
    character(len=2048) :: a
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 2
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:4) == 'kind') cycle
      call tab_fields(line, f, n)
      if (n < 6) cycle
      read (f(3), *) s
      read (f(4), *) df
      read (f(5), *) p
      read (f(6), *) me
      a = f(2)
      select case (trim(f(1)))
      case ('indep')
        k = count_numbers(spaced(a))
        read (spaced(a), *) nr, nc, t(1:k - 2)
        call rm_chi_square_independence(t(1:k - 3), nr, nc, t(k - 2) == 1, r, status)
        call verify(status, r, s, df, p, me, a)
      case ('gindep')
        k = count_numbers(spaced(a))
        read (spaced(a), *) nr, nc, t(1:k - 2)
        call rm_g_test_independence(t(1:k - 2), nr, nc, r, status)
        call verify(status, r, s, df, p, -1.0d0, a)
      case ('cramer')
        k = count_numbers(spaced(a))
        read (spaced(a), *) nr, nc, t(1:k - 2)
        call rm_cramers_v(t(1:k - 2), nr, nc, v, status)
        if (status /= 0) call fail('cramer status')
        call check(v, s, 1.0d-12, 'cramer '//trim(a))
        replayed = replayed + 1
      case ('phi')
        read (spaced(a), *) t(1:4)
        call rm_phi_coefficient(t(1), t(2), t(3), t(4), v, status)
        if (status /= 0) call fail('phi status')
        call check(v, s, 1.0d-12, 'phi '//trim(a))
        replayed = replayed + 1
      case ('gof', 'ggof')
        semi = index(a, ';')
        read (a(1:semi - 1), *) par
        a = a(semi + 1:)
        semi = index(a, ';')
        k = count_numbers(spaced(a(1:semi - 1)))
        read (spaced(a(1:semi - 1)), *) t(1:k)
        read (spaced(a(semi + 1:)), *) e(1:k)
        if (trim(f(1)) == 'gof') then
          call rm_chi_square_gof(t(1:k), e(1:k), par, r, status)
          call verify(status, r, s, df, p, me, f(2))
        else
          call rm_g_test_gof(t(1:k), e(1:k), par, r, status)
          call verify(status, r, s, df, p, -1.0d0, f(2))
        end if
      case ('mcnemar')
        read (spaced(a), *) t(1:3)
        call rm_mcnemar(t(1), t(2), t(3) == 1, m, status)
        if (status /= 0) call fail('mcnemar status')
        call check(m%statistic, s, 1.0d-12, 'mcnemar statistic '//trim(a))
        if (t(1) + t(2) > 1000) then
          call check(m%p_value, p, 1.0d-10, 'mcnemar p '//trim(a))
        else
          call check(m%p_value, p, 1.0d-12, 'mcnemar p '//trim(a))
        end if
        replayed = replayed + 1
      end select
    end do
    close (unit)
  end subroutine replay_categorical

  function count_numbers(text) result(k)
    character(len=*), intent(in) :: text
    integer :: k, i
    logical :: inside
    k = 0
    inside = .false.
    do i = 1, len_trim(text)
      if (text(i:i) /= ' ') then
        if (.not. inside) k = k + 1
        inside = .true.
      else
        inside = .false.
      end if
    end do
  end function count_numbers

  subroutine verify(status, r, s, df, p, me, what)
    integer(c_int32_t), intent(in) :: status
    type(rm_categorical), intent(in) :: r
    real(c_double), intent(in) :: s, df, p, me
    character(len=*), intent(in) :: what
    if (status /= 0) call fail('status '//trim(what))
    call check(r%statistic, s, 1.0d-12, 'statistic '//trim(what))
    if (r%df /= df) call fail('df '//trim(what))
    call check(r%p_value, p, 1.0d-10, 'p '//trim(what))
    if (me >= 0.0d0) call check(r%min_expected, me, 1.0d-12, 'min expected '//trim(what))
    replayed = replayed + 1
  end subroutine verify

  function method_code(name) result(c)
    character(len=*), intent(in) :: name
    integer :: c
    select case (trim(name))
    case ('bonferroni'); c = 0
    case ('sidak'); c = 1
    case ('holm'); c = 2
    case ('holm-sidak'); c = 3
    case ('hochberg'); c = 4
    case ('bh'); c = 5
    case ('by'); c = 6
    case default; c = -1
    end select
  end function method_code

  subroutine replay_p_adjust(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    character(len=700) :: f(5)
    real(c_double) :: p(100), out(100), want(100), alpha, hand(4), hand_out(4)
    integer(c_size_t) :: work(100), cnt
    integer(c_int8_t) :: flags(100)
    integer :: unit, ios, n, m, i, id, code, nrej
    integer(c_int32_t) :: status
    hand = [0.01d0, 0.04d0, 0.03d0, 0.005d0]
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 2
    m = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call tab_fields(line, f, n)
      select case (trim(f(1)))
      case ('P')
        read (f(2), *) id
        read (f(3), *) p(1:count_numbers(f(3)))
        m = count_numbers(f(3))
      case ('R')
        read (f(2), *) id
        read (f(4), *) alpha
        code = method_code(f(3))
        call rm_reject(p(1:m), alpha, code, flags(1:m), work(1:m), cnt, status)
        if (status /= 0) call fail('reject status')
        nrej = 0
        do i = 1, m
          if (flags(i) /= merge(1, 0, f(5)(i:i) == '1')) call fail('flag '//trim(f(3)))
          nrej = nrej + flags(i)
        end do
        if (int(cnt) /= nrej) call fail('reject count')
        call rm_p_adjust(p(1:m), code, out(1:m), work(1:m), status)
        if (status /= 0) call fail('p_adjust status')
        do i = 1, m
          if (xor_flag(out(i) <= alpha, flags(i) == 1)) call fail('adjusted vs flag '//trim(f(3)))
        end do
        replayed = replayed + 1
      case ('H')
        code = method_code(f(2))
        call rm_p_adjust(hand, code, hand_out, work(1:4), status)
        if (status /= 0) call fail('hand status')
        read (f(3), *) want(1:4)
        do i = 1, 4
          if (abs(hand_out(i) - want(i)) > 1.0d-12) call fail('hand '//trim(f(2)))
        end do
        replayed = replayed + 1
      end select
    end do
    close (unit)
  end subroutine replay_p_adjust

  logical function xor_flag(a, b)
    logical, intent(in) :: a, b
    xor_flag = a .neqv. b
  end function xor_flag

  subroutine rejected_inputs()
    integer(c_int32_t) :: status
    type(rm_categorical) :: r
    type(rm_test_result) :: m
    type(rm_error_detail) :: detail
    real(c_double) :: v, out(2)
    integer(c_size_t) :: work(2)
    integer(c_int64_t) :: t(4)
    t = [10_c_int64_t, 20_c_int64_t, 30_c_int64_t, 40_c_int64_t]
    call rm_chi_square_independence(t, 3, 2, .false., r, status, detail)
    if (status /= RM_INVALID_INPUT) call fail('table of wrong size')
    call rm_mcnemar(0_c_int64_t, 0_c_int64_t, .true., m, status, detail)
    if (status == 0) call fail('mcnemar with no discordant pairs')
    call rm_cramers_v(t, 0, 2, v, status)
    if (status == 0) call fail('table with no rows')
    call rm_p_adjust([0.5d0, 2.0d0], 2, out, work, status, detail)
    if (status /= RM_INVALID_INPUT) call fail('p-value above one')
    call rm_p_adjust([0.5d0, 0.1d0], 9, out, work, status, detail)
    if (status /= RM_INVALID_INPUT) call fail('unknown method code')
    replayed = replayed + 1
  end subroutine rejected_inputs

end program test_counts
