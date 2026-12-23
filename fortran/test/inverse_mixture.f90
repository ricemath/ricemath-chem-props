! Given generated references, when both wrapper precisions are called, then values agree
! and an invalid input returns an error without stopping the process.
program inverse_mixture
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops
  implicit none
  character(len=2048) :: line, path
  character(len=512) :: col(6)
  character(len=64) :: name
  real(c_double) :: a(16), b(16), extra(3), want, out, tolerance
  real(c_float) :: af(16), bf(16), ef(3), out32
  integer(c_int32_t) :: status
  integer :: u, ios, file, i, j, start, n, m, rows, precision, invalid
  rows = 0
  do file = 1, 2
    path = '../tests/data/inverse.tsv'
    if (file == 2) path = '../tests/data/mixture.tsv'
    open(newunit=u, file=trim(path), status='old', action='read')
    do
      read(u, '(a)', iostat=ios) line
      if (ios < 0) exit
      if (ios /= 0) error stop 'reference read failed'
      if (line(1:1) == '#') cycle
      col = ''
      j = 1
      start = 1
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) then
          col(j) = line(start:i-1)
          j = j + 1
          start = i + 1
        end if
      end do
      col(j) = line(start:len_trim(line))
      name = col(1)(1:64)
      n = count_numbers(col(2))
      a = 0
      b = 0
      extra = 0
      read(col(2), *) a(1:n)
      if (file == 1) then
        read(col(3), *) want
        do i = 1, 3
          read(col(i+3), *) extra(i)
        end do
        tolerance = 1e-8_c_double * want
      else
        m = count_numbers(col(3))
        read(col(3), *) b(1:m)
        if (trim(col(4)) /= '-') read(col(4), *) extra(1)
        read(col(5), *) want
        tolerance = 4 * epsilon(want) * max(abs(want), 1e-300_c_double)
      end if
      do precision = 1, 2
        do invalid = 0, 1
          af = real(a, c_float)
          bf = real(b, c_float)
          ef = real(extra, c_float)
          if (invalid == 1) then
            if (file == 1) then
              extra(3) = extra(2)
              ef(3) = ef(2)
            else
              a(1) = -1
              af(1) = -1
            end if
          end if
          if (precision == 1) then
            select case(trim(name))
            case('wagner_temperature')
              call wagner_temperature( &
                a(1:4), a(5), a(6), extra(1), extra(2), extra(3), out, status)
            case('wagner36_temperature')
              call wagner36_temperature( &
                a(1:4), a(5), a(6), extra(1), extra(2), extra(3), out, status)
            case('dippr_100_temperature')
              call dippr_100_temperature( &
                a(1:5), extra(1), extra(2), extra(3), out, status)
            case('dippr_101_temperature')
              call dippr_101_temperature( &
                a(1:5), extra(1), extra(2), extra(3), out, status)
            case('dippr_102_temperature')
              call dippr_102_temperature( &
                a(1:4), extra(1), extra(2), extra(3), out, status)
            case('dippr_104_temperature')
              call dippr_104_temperature( &
                a(1:5), extra(1), extra(2), extra(3), out, status)
            case('dippr_105_temperature')
              call dippr_105_temperature( &
                a(1:4), extra(1), extra(2), extra(3), out, status)
            case('dippr_106_temperature')
              call dippr_106_temperature( &
                a(1:5), a(6), extra(1), extra(2), extra(3), out, status)
            case('dippr_107_temperature')
              call dippr_107_temperature( &
                a(1:5), extra(1), extra(2), extra(3), out, status)
            case('kay_tc')
              call kay_tc( &
                a(1:n), b(1:m), out, status)
            case('kay_pc')
              call kay_pc( &
                a(1:n), b(1:m), out, status)
            case('kay_omega')
              call kay_omega( &
                a(1:n), b(1:m), out, status)
            case('lorentz_sigma')
              call lorentz_sigma( &
                a(1), b(1), out, status)
            case('berthelot_epsilon')
              call berthelot_epsilon( &
                a(1), b(1), extra(1), out, status)
            case default
              error stop 'unknown reference function'
            end select
          else
            select case(trim(name))
            case('wagner_temperature')
              call wagner_temperature_f32( &
                af(1:4), af(5), af(6), ef(1), ef(2), ef(3), out32, status)
            case('wagner36_temperature')
              call wagner36_temperature_f32( &
                af(1:4), af(5), af(6), ef(1), ef(2), ef(3), out32, status)
            case('dippr_100_temperature')
              call dippr_100_temperature_f32( &
                af(1:5), ef(1), ef(2), ef(3), out32, status)
            case('dippr_101_temperature')
              call dippr_101_temperature_f32( &
                af(1:5), ef(1), ef(2), ef(3), out32, status)
            case('dippr_102_temperature')
              call dippr_102_temperature_f32( &
                af(1:4), ef(1), ef(2), ef(3), out32, status)
            case('dippr_104_temperature')
              call dippr_104_temperature_f32( &
                af(1:5), ef(1), ef(2), ef(3), out32, status)
            case('dippr_105_temperature')
              call dippr_105_temperature_f32( &
                af(1:4), ef(1), ef(2), ef(3), out32, status)
            case('dippr_106_temperature')
              call dippr_106_temperature_f32( &
                af(1:5), af(6), ef(1), ef(2), ef(3), out32, status)
            case('dippr_107_temperature')
              call dippr_107_temperature_f32( &
                af(1:5), ef(1), ef(2), ef(3), out32, status)
            case('kay_tc')
              call kay_tc_f32( &
                af(1:n), bf(1:m), out32, status)
            case('kay_pc')
              call kay_pc_f32( &
                af(1:n), bf(1:m), out32, status)
            case('kay_omega')
              call kay_omega_f32( &
                af(1:n), bf(1:m), out32, status)
            case('lorentz_sigma')
              call lorentz_sigma_f32( &
                af(1), bf(1), out32, status)
            case('berthelot_epsilon')
              call berthelot_epsilon_f32( &
                af(1), bf(1), ef(1), out32, status)
            case default
              error stop 'unknown reference function'
            end select
            out = real(out32, c_double)
          end if
          if (invalid == 1) then
            if (status == 0) error stop 'invalid input accepted'
          else
            if (status /= 0) then
              print *, trim(name), status
              error stop 'valid input rejected'
            end if
            if (precision == 2) then
              if (file == 1) then
                tolerance = 1e-5_c_double * want
              else
                tolerance = 4 * real(epsilon(out32), c_double) * max(abs(want), 1e-300_c_double)
              end if
            end if
            if (abs(out - want) > tolerance) then
              print *, trim(name), out, want
              error stop 'reference differs'
            end if
          end if
        end do
        ! Restore the original inputs after the invalid call.
        read(col(2), *) a(1:n)
        if (file == 1) read(col(6), *) extra(3)
      end do
      rows = rows + 1
    end do
    close(u)
  end do
  if (rows < 14) error stop 'missing reference rows'
  print *, 'inverse-mixture reference and invalid inputs pass:', rows
contains
  integer function count_numbers(text) result(total)
    character(len=*), intent(in) :: text
    integer :: k
    total = 0
    do k = 1, len_trim(text)
      if (text(k:k) /= ' ') then
        if (k == 1) then
          total = total + 1
        else if (text(k-1:k-1) == ' ') then
          total = total + 1
        end if
      end if
    end do
  end function
end program
