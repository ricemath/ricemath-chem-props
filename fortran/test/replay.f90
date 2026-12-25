! Replays every row of the native fixture results through the Fortran module.
! The file named by RICEMATH_CHEM_PROPS_RESULTS holds one R line per row (tab separated:
! R, type, function number, case, argument bits, result bits, status, detail) and an END line.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops
  use replay_dispatch
  implicit none
  character(len=:), allocatable :: line, path
  character(len=32) :: field, want_field
  integer :: unit, ios, length, rows, bad, num, nout, na, i, nresult, count, k
  integer(c_int32_t) :: status, want_status
  real(c_double) :: args(512), out(16)
  integer(c_int64_t) :: bits, want
  character(len=1), parameter :: tab = achar(9)
  integer :: p(8)
  logical :: is32
  integer, parameter :: maxline = 8192

  call get_environment_variable('RICEMATH_CHEM_PROPS_RESULTS', length=length)
  if (length == 0) then
    print '(a)', 'FAIL: RICEMATH_CHEM_PROPS_RESULTS must name the native fixture results'
    error stop 1
  end if
  allocate (character(len=length) :: path)
  call get_environment_variable('RICEMATH_CHEM_PROPS_RESULTS', path)
  allocate (character(len=maxline) :: line)
  open (newunit=unit, file=path, status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'FAIL: cannot open results file'
    error stop 1
  end if
  rows = 0
  bad = 0
  count = -1
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) count
      exit
    end if
    k = 0
    p = 0
    do i = 1, len_trim(line)
      if (line(i:i) == tab) then
        k = k + 1
        if (k <= 7) p(k) = i
      end if
    end do
    if (k /= 7) then
      print '(a)', 'FAIL: bad line'
      error stop 1
    end if
    is32 = line(p(1) + 1:p(2) - 1) == 'f32'
    read (line(p(2) + 1:p(3) - 1), *) num
    na = 0
    call parse_bits(line(p(4) + 1:p(5) - 1), args, na)
    read (line(p(6) + 1:p(7) - 1), *) want_status
    want_field = trim(line(p(7) + 1:))
    if (want_field == '-') want_field = ''
    call dispatch(is32, num, args, na, out, nout, status, field)
    rows = rows + 1
    if (status /= want_status) then
      bad = bad + 1
      print '(a,i0,a,i0,a,i0)', 'DIFF function ', num, ' status ', status, ' want ', want_status
      cycle
    end if
    if (status == 0) then
      nresult = 0
      if (line(p(5) + 1:p(6) - 1) /= '-') nresult = (p(6) - p(5)) / 17
      if (nresult /= nout) then
        bad = bad + 1
        print '(a,i0)', 'DIFF result count, function ', num
        cycle
      end if
      do i = 1, nout
        bits = transfer(out(i), bits)
        want = hex_at(line(p(5) + 1:p(6) - 1), i)
        if (bits /= want) then
          bad = bad + 1
          print '(a,i0,a,i0)', 'DIFF result bits, function ', num, ' value ', i
          exit
        end if
      end do
    else if (trim(field) /= trim(want_field)) then
      bad = bad + 1
      print '(a,i0,a,a,a,a)', 'DIFF detail, function ', num, ' ', trim(field), ' want ', trim(want_field)
    end if
  end do
  close (unit)
  if (count /= rows .or. rows == 0) then
    print '(a,i0,a,i0)', 'FAIL: END says ', count, ', replayed ', rows
    error stop 1
  end if
  if (bad /= 0) then
    print '(i0,a)', bad, ' rows differ'
    error stop 1
  end if
  print '(a,i0,a)', 'replay ok: ', rows, ' rows'

contains

  function hex_at(text, n) result(v)
    character(len=*), intent(in) :: text
    integer, intent(in) :: n
    integer(c_int64_t) :: v
    integer :: j, d, s
    v = 0
    s = 17*(n - 1)
    do j = 1, 16
      d = index('0123456789abcdef', text(s + j:s + j)) - 1
      v = ior(ishft(v, 4), int(d, c_int64_t))
    end do
  end function

  subroutine parse_bits(text, a, n)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: a(:)
    integer, intent(out) :: n
    integer :: j
    n = 0
    if (text == '-') return
    n = (len(text) + 1) / 17
    do j = 1, n
      a(j) = transfer(hex_at(text, j), a(j))
    end do
  end subroutine
end program replay
