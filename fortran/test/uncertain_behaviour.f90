! Behaviour of the measured generics: correlation, exact inputs, bad deviations, notes.
program uncertain_behaviour
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_chemprops_uncertain
  implicit none
  integer :: failures
  type(measured_out) :: o, id
  integer(c_int32_t) :: st
  character(len=32) :: f
  real(c_double) :: r(2, 2), var, nan, plain, u2(2)
  integer :: i, j

  failures = 0
  nan = ieee_value(nan, ieee_quiet_nan)
  f = ''

  ! Plain call through the generic name still works and gives the nominal value.
  call joback_tc(400.0_c_double, 0.2_c_double, plain, st)
  call expect(st == 0, 'plain call through the generic')
  call joback_tc(measured(400.0_c_double, 1.0_c_double), exact(0.2_c_double), id, st)
  call expect(st == 0, 'measured call status')
  call expect(abs(id%value - plain) <= 0, 'nominal equals plain')
  call expect(id%count == 2, 'two gradient entries')

  ! Omitted correlation means identity.
  var = (id%gradient(1) * 1.0_c_double)**2
  call expect(abs(id%std_dev**2 - var) <= 1.0e-9_c_double * var, 'exact second input adds nothing')

  ! A supplied identity matrix gives the same result.
  r = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
  call joback_tc(measured(400.0_c_double, 1.0_c_double), measured(0.2_c_double, 0.1_c_double), id, st)
  call joback_tc(measured(400.0_c_double, 1.0_c_double), measured(0.2_c_double, 0.1_c_double), o, st, corr=r)
  call expect(st == 0 .and. abs(o%std_dev - id%std_dev) <= 1.0e-12_c_double * id%std_dev, 'identity matrix')

  ! Correlated: variance is the sum of g(i) g(j) u(i) u(j) r(i,j).
  r = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
  call joback_tc(measured(400.0_c_double, 1.0_c_double), measured(0.2_c_double, 0.1_c_double), o, st, corr=r)
  u2 = [1.0_c_double, 0.1_c_double]
  var = 0
  do i = 1, 2
    do j = 1, 2
      var = var + o%gradient(i) * o%gradient(j) * u2(i) * u2(j) * r(i, j)
    end do
  end do
  call expect(st == 0 .and. abs(o%std_dev**2 - var) <= 1.0e-9_c_double * var, 'correlated variance')

  ! All inputs exact: zero deviation.
  call joback_tc(exact(400.0_c_double), exact(0.2_c_double), o, st)
  call expect(st == 0 .and. abs(o%std_dev) <= 0, 'all exact gives zero deviation')

  ! A wrong correlation shape is an invalid input.
  call joback_tc(measured(400.0_c_double, 1.0_c_double), exact(0.2_c_double), o, st, f, corr=r(1:1, 1:1))
  call expect(st /= 0 .and. error_kind(st) == RM_INVALID_INPUT .and. trim(f) == 'r', 'bad correlation shape')

  ! A bad deviation names std_dev.
  f = ''
  call joback_tc(measured(400.0_c_double, -1.0_c_double), exact(0.2_c_double), o, st, f)
  call expect(st /= 0 .and. trim(f) == 'std_dev', 'negative deviation names std_dev')
  f = ''
  call joback_tc(measured(400.0_c_double, nan), exact(0.2_c_double), o, st, f)
  call expect(st /= 0 .and. trim(f) == 'std_dev', 'NaN deviation names std_dev')
  f = ''
  call joback_tc(measured(400.0_c_double, ieee_value(nan, ieee_positive_inf)), exact(0.2_c_double), o, st, f)
  call expect(st /= 0 .and. trim(f) == 'std_dev', 'infinite deviation names std_dev')

  ! A bad nominal input keeps the core reason.
  f = ''
  call joback_tc(measured(nan, 1.0_c_double), exact(0.2_c_double), o, st, f)
  call expect(st /= 0 .and. trim(f) /= 'std_dev' .and. len_trim(f) > 0, 'bad nominal keeps its own field')

  ! Notes: a plain call with a small deviation has none; a large one is near a limit and still succeeds.
  call joback_tc(measured(400.0_c_double, 1.0e-6_c_double), exact(0.2_c_double), o, st)
  call expect(o%note == 0 .and. len(note_text(o)) == 0, 'no note for a small deviation')
  call joback_tc(measured(400.0_c_double, 1.0e10_c_double), exact(0.2_c_double), o, st)
  call expect(st == 0, 'a wide deviation still succeeds')
  call expect(note_kind(o) == 0 .or. note_kind(o) == RM_NOTE_NEAR_LIMIT, 'a wide deviation gives a near_limit note or none')
  print *, st, o%note, note_text(o), o%value
  if (note_kind(o) == RM_NOTE_NEAR_LIMIT) then
    call expect(index(note_text(o), 'near_limit') == 1, 'the note text names near_limit')
    call expect(note_position(o) >= 1, 'the note names an input position')
  end if

  if (failures /= 0) error stop 1
  print '(a)', 'uncertain_behaviour ok'

contains

  subroutine expect(condition, text)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: text
    if (.not. condition) then
      failures = failures + 1
      print '(a,a)', 'FAIL: ', text
    end if
  end subroutine
end program uncertain_behaviour
