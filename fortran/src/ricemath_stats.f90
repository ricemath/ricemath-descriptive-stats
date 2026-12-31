! Descriptive statistics for Fortran. Every function calls the C library and returns a status code
! instead of stopping the program. A status of zero means success.
module ricemath_stats
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_stats_types
  use ricemath_stats_generated
  implicit none
  public

  interface
    function c_error_kind(code) bind(c, name='rm_stats_error_kind')
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: c_error_kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name='rm_stats_error_kind_name')
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: c_error_kind_name
    end function c_error_kind_name
    function c_version() bind(c, name='rm_stats_version')
      import :: c_ptr
      type(c_ptr) :: c_version
    end function c_version
    function c_fit_work_len(n, p) bind(c, name='rm_stats_fit_work_len')
      import :: c_size_t
      integer(c_size_t), value :: n, p
      integer(c_size_t) :: c_fit_work_len
    end function c_fit_work_len
    function c_theil_sen_work_len(n) bind(c, name='rm_stats_theil_sen_work_len')
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: c_theil_sen_work_len
    end function c_theil_sen_work_len
    function c_ks_one_sample_work_len(n) bind(c, name='rm_stats_ks_one_sample_work_len')
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: c_ks_one_sample_work_len
    end function c_ks_one_sample_work_len
  end interface

  interface rm_limit_exists
    module procedure rm_limit_exists_f64, rm_limit_exists_f32
  end interface rm_limit_exists

contains

  ! True when a limit of the ratio of two means exists; false when the library gives NaN for it.
  pure function rm_limit_exists_f64(limit) result(exists)
    real(c_double), intent(in) :: limit
    logical :: exists
    exists = .not. ieee_is_nan(limit)
  end function rm_limit_exists_f64

  pure function rm_limit_exists_f32(limit) result(exists)
    real(c_float), intent(in) :: limit
    logical :: exists
    exists = .not. ieee_is_nan(limit)
  end function rm_limit_exists_f32

  ! The length of the scratch array of rm_ks_one_sample (exact method) and rm_kolmogorov_exact_sf for n values.
  function rm_ks_one_sample_work_len(n) result(length)
    integer, intent(in) :: n
    integer :: length
    length = int(c_ks_one_sample_work_len(int(n, c_size_t)))
  end function rm_ks_one_sample_work_len

  ! The length of the work array of rm_poly_fit and rm_multi_fit for n points and p columns.
  function rm_fit_work_len(n, p) result(length)
    integer, intent(in) :: n, p
    integer :: length
    length = int(c_fit_work_len(int(n, c_size_t), int(p, c_size_t)))
  end function rm_fit_work_len

  ! The length of the work array of rm_theil_sen for n points.
  function rm_theil_sen_work_len(n) result(length)
    integer, intent(in) :: n
    integer :: length
    length = int(c_theil_sen_work_len(int(n, c_size_t)))
  end function rm_theil_sen_work_len

  ! The kind of an error: RM_OK, RM_INVALID_INPUT, RM_NO_VALUE and so on.
  function rm_error_kind(status) result(kind_code)
    integer(c_int32_t), intent(in) :: status
    integer(c_int32_t) :: kind_code
    kind_code = c_error_kind(status)
  end function rm_error_kind

  ! The name of the kind of an error, for example "invalid_input".
  function rm_error_kind_name(status) result(text)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: text
    text = c_string(c_error_kind_name(status))
  end function rm_error_kind_name

  ! The version of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    text = c_string(c_version())
  end function rm_version

  ! The name of the failing input in an error detail, for example "data".
  function rm_detail_field(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%field)
  end function rm_detail_field

  ! The reason in an error detail.
  function rm_detail_reason(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%reason)
  end function rm_detail_reason

  function from_chars(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i, n
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function from_chars

  function c_string(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(pointer)) then
      text = ''
      return
    end if
    call c_f_pointer(pointer, chars, [256])
    n = 0
    do while (n < 256)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function c_string
end module ricemath_stats
