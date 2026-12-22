! Fin reference replay through generated Fortran wrappers.
program fin
  use, intrinsic :: iso_c_binding
  use ricemath_htconv
  use replay_dispatch
  implicit none
  character(len=512) :: line
  character(len=64) :: name
  character(len=32) :: file
  real(c_double) :: a(3), expected, k, value, tolerance
  integer :: unit, ios, pass, precision, n, count
  integer(c_int32_t) :: status, oor
  type(htconv_error_detail) :: detail
  logical :: found
  k = 0
  count = 0
  do pass = 1, 2
    file = 'fin.tsv'
    if (pass == 2) file = 'annular_fin.tsv'
    open(newunit=unit, file='../tests/data/fin/' // trim(file), status='old')
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function' .or. line(1:8) == 'inner_mr') cycle
      if (pass == 1) then
        read(line, *) name, a, expected, k
      else
        name = 'annular_fin_efficiency_convective_tip'
        read(line, *) a, expected
      end if
      n = arity(name)
      do precision = 1, 2
        tolerance = k * 2.0_c_double**(-52)
        if (precision == 2) tolerance = k * 2.0_c_double**(-23)
        if (pass == 2) then
          tolerance = 2e-11_c_double
          if (precision == 2) tolerance = 4e-6_c_double
        end if
        call call_by_name(name, precision == 2, a(1:n), value, oor, status, detail, found)
        if (.not. found .or. status /= 0 .or. oor /= 0) error stop 'fin call failed'
        if (abs(value - expected) > tolerance * abs(expected)) error stop 'fin value differs'
        count = count + 1
      end do
      a(1) = -1
      do precision = 1, 2
        call call_by_name(name, precision == 2, a(1:n), value, oor, status, detail, found)
        if (.not. found .or. status /= 257) error stop 'missing fin error'
      end do
    end do
    close(unit)
  end do
  ! Given the documented examples, both precision overloads return their stated outputs.
  do precision = 1, 2
    a = [0.0_c_double, 0.0_c_double, 0.0_c_double]
    call call_by_name('straight_fin_efficiency_adiabatic_tip', precision == 2, &
                      a(1:1), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
    a = [0.0_c_double, 0.0_c_double, 0.0_c_double]
    call call_by_name('straight_fin_efficiency_convective_tip', precision == 2, &
                      a(1:2), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
    a = [0.0_c_double, 0.0_c_double, 0.0_c_double]
    call call_by_name('pin_fin_efficiency_adiabatic_tip', precision == 2, &
                      a(1:1), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
    a = [0.0_c_double, 0.0_c_double, 0.0_c_double]
    call call_by_name('pin_fin_efficiency_convective_tip', precision == 2, &
                      a(1:2), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
    a = [1.0_c_double, 1.0_c_double, 0.0_c_double]
    call call_by_name('corrected_fin_length', precision == 2, &
                      a(1:2), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 2.0_c_double) &
      error stop 'documented fin output differs'
    a = [0.5_c_double, 1.0_c_double, 2.0_c_double]
    call call_by_name('overall_surface_efficiency', precision == 2, &
                      a(1:3), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 0.75_c_double) &
      error stop 'documented fin output differs'
    a = [1.0_c_double, 1.0_c_double, 0.0_c_double]
    call call_by_name('annular_fin_efficiency_adiabatic_tip', precision == 2, &
                      a(1:2), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
    a = [1.0_c_double, 1.0_c_double, 1.0_c_double]
    call call_by_name('annular_fin_efficiency_convective_tip', precision == 2, &
                      a(1:3), value, oor, status, detail, found)
    if (.not. found .or. status /= 0 .or. value /= 1.0_c_double) &
      error stop 'documented fin output differs'
  end do
  if (count < 480) error stop 'incomplete fin references'
  print *, 'Fortran fin references and errors:', count
end program fin
