! Checks that input the C library rejects gives a status to the caller and does not stop
! the process, and that the helper functions work.
program check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_chemprops
  implicit none
  integer(c_int32_t) :: status, ok
  real(c_double) :: out, nan, short(2)
  character(len=32) :: field
  type(rm_record) :: rec
  integer :: failures

  failures = 0
  nan = ieee_value(nan, ieee_quiet_nan)

  ! Not a number must be rejected, and the process must go on.
  field = ''
  call joback_tb(nan, out, status, field)
  call expect(status /= 0, 'joback_tb rejects NaN')
  call expect(error_kind(status) == RM_INVALID_INPUT, 'the kind of the NaN error is invalid input')
  call expect(error_position(status) == 0, 'the NaN error names parameter 0')
  call expect(len_trim(field) > 0, 'the NaN error names a field')
  call expect(error_kind_name(status) /= '', 'the error kind has a name')

  ! An array that is too short is rejected before the C call.
  short = 1.0_c_double
  call dippr_100(short, 300.0_c_double, out, status, field)
  call expect(status /= 0, 'dippr_100 rejects a short array')
  call expect(error_position(status) == 0, 'the short array is parameter 0')
  call expect(trim(field) == 'c', 'the short array error names c')

  ! Text that is not an InChIKey is not an error: the result says no.
  call is_inchikey('not a key', ok, status)
  call expect(status == 0 .and. ok == 0, 'is_inchikey says no for plain text')

  ! A record text that does not parse is an error and not a stop.
  call parse_record('this is not a record', rec, status, field)
  call expect(status /= 0, 'parse_record rejects bad text')

  ! An empty group list: the call returns, with a status or a value.
  call group_sum(short(1:0), short(1:0), out, status)
  call expect(status >= 0, 'group_sum with empty lists returns')

  call expect(len(version()) > 0, 'the version text is not empty')

  if (failures /= 0) error stop 1
  print '(a)', 'check ok'

contains

  subroutine expect(condition, text)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: text
    if (.not. condition) then
      failures = failures + 1
      print '(a,a)', 'FAIL: ', text
    end if
  end subroutine
end program check
