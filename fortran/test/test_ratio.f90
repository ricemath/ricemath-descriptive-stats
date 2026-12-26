! Replays tests/data/ratio.tsv for the ratio of two sample means: the kind and the limits agree with
! the oracle rows. A limit that does not exist is NaN and rm_limit_exists says so. The data folder
! is RICEMATH_DATA (default tests/data).
program test_ratio
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none

  integer, parameter :: line_len = 8000, field_len = 4000
  integer :: failures = 0, replayed = 0, unit, io, n
  character(len=512) :: dir
  character(len=line_len) :: line
  character(len=field_len) :: f(12)
  integer :: status

  dir = 'tests/data'
  call get_environment_variable('RICEMATH_DATA', status=status, value=dir)
  if (status /= 0) dir = 'tests/data'
  open (newunit=unit, file=trim(dir)//'/ratio.tsv', status='old', action='read', iostat=io)
  if (io /= 0) error stop 'cannot open ratio.tsv'
  do
    read (unit, '(a)', iostat=io) line
    if (io /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    call split_tabs(line, f, n)
    if (n >= 11) call replay_row()
  end do
  close (unit)
  call smoke()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' ratio rows, ', failures, ' failures'
  if (replayed < 100) then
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

  subroutine split_tabs(text, fields, count)
    character(len=*), intent(in) :: text
    character(len=field_len), intent(out) :: fields(:)
    integer, intent(out) :: count
    integer :: i, start
    count = 0
    start = 1
    fields = ''
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(i:i) == achar(9)) then
        if (count < size(fields)) then
          count = count + 1
          if (i > start) fields(count) = text(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function number

  function numbers(text, count) result(v)
    character(len=*), intent(in) :: text
    integer, intent(in) :: count
    real(c_double) :: v(count)
    read (text, *) v
  end function numbers

  function list_size(text) result(count)
    character(len=*), intent(in) :: text
    integer :: count, i
    count = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ',') count = count + 1
    end do
  end function list_size

  function kind_code(name) result(code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: code
    select case (trim(name))
    case ('bounded')
      code = RM_RATIO_BOUNDED
    case ('outside')
      code = RM_RATIO_OUTSIDE
    case default
      code = RM_RATIO_UNLIMITED
    end select
  end function kind_code

  subroutine replay_row()
    type(rm_ratio_result) :: r
    integer(c_int32_t) :: st
    integer(c_int32_t) :: variances
    real(c_double) :: confidence, a(3), b(3), first, second, scale, got1, got2
    logical :: want_exists
    variances = 0
    if (trim(f(4)) == 'welch') variances = 1
    confidence = number(f(5))
    select case (trim(f(1)))
    case ('ratio_of_means_from_summary')
      a = numbers(f(2), 3)
      b = numbers(f(3), 3)
      call rm_ratio_of_means_from_summary(a(1), a(2), int(a(3), c_size_t), b(1), b(2), int(b(3), c_size_t), &
                                          variances, confidence, r, st)
    case ('ratio_of_means_paired')
      call rm_ratio_of_means_paired(numbers(f(2), list_size(f(2))), numbers(f(3), list_size(f(3))), confidence, r, st)
    case default
      call rm_ratio_of_means(numbers(f(2), list_size(f(2))), numbers(f(3), list_size(f(3))), variances, confidence, r, st)
    end select
    if (st /= RM_OK) then
      call fail('status of '//trim(f(1)))
      return
    end if
    if (r%kind /= kind_code(f(6))) then
      call fail('kind of '//trim(f(1))//' '//trim(f(6)))
      return
    end if
    if (r%kind == RM_RATIO_UNLIMITED) then
      if (rm_limit_exists(r%lower) .or. rm_limit_exists(r%upper) .or. rm_limit_exists(r%up_to) &
          .or. rm_limit_exists(r%from)) call fail('unlimited gives a number')
      replayed = replayed + 1
      return
    end if
    first = number(f(10))
    second = number(f(11))
    scale = max(abs(first), abs(second), abs(number(f(7))))
    want_exists = r%kind == RM_RATIO_BOUNDED
    if (want_exists) then
      got1 = r%lower
      got2 = r%upper
      if (rm_limit_exists(r%up_to) .or. rm_limit_exists(r%from)) call fail('bounded has half-lines')
    else
      got1 = r%up_to
      got2 = r%from
      if (rm_limit_exists(r%lower) .or. rm_limit_exists(r%upper)) call fail('outside has an interval')
    end if
    if (.not. (abs(got1 - first) <= 1.0e-9_c_double * scale)) call fail('first limit of '//trim(f(1)))
    if (.not. (abs(got2 - second) <= 1.0e-9_c_double * scale)) call fail('second limit of '//trim(f(1)))
    replayed = replayed + 1
  end subroutine replay_row

  subroutine smoke()
    type(rm_ratio_result) :: r
    type(rm_ratio_result_f32) :: r32
    integer(c_int32_t) :: st
    call rm_ratio_of_means_paired([0.1_c_double, -0.2_c_double, 0.15_c_double, -0.1_c_double], &
                                  [0.2_c_double, 0.1_c_double, -0.3_c_double, 0.05_c_double], 0.95_c_double, r, st)
    if (st /= RM_OK) call fail('paired status')
    if (rm_limit_exists(r%lower) .or. rm_limit_exists(r%upper)) call fail('unlimited paired gives a number')
    call rm_ratio_of_means_f32([1.0_c_float, 2.0_c_float, 3.0_c_float], [4.0_c_float, 5.0_c_float, 6.0_c_float], &
                               0_c_int32_t, 0.9_c_float, r32, st)
    if (st /= RM_OK) call fail('f32 status')
    if (.not. rm_limit_exists(r32%lower)) call fail('f32 lower missing')
    call rm_ratio_of_means([1.0_c_double], [2.0_c_double, 3.0_c_double], 0_c_int32_t, 0.9_c_double, r, st)
    if (rm_error_kind(st) /= RM_INVALID_INPUT) call fail('one value is rejected')
  end subroutine smoke
end program test_ratio
