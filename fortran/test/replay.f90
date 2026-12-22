! Replay of the cases of the repository's own fixtures. The gate writes the results of the
! core library to a tab-separated file (path in RICEMATH_HT_CONV_RESULTS); each row is called
! through the Fortran binding and compared in status, value bits, range flag and field name.
program replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64, error_unit
  use ricemath_htconv
  use replay_dispatch
  implicit none
  character(len=:), allocatable :: path
  character(len=4096) :: line
  character(len=64) :: names(n_functions)
  logical :: seen(n_functions, 2)
  integer :: unit, ios, length, rows(2), differences, i, k, n_end
  logical :: ok

  rows = 0
  differences = 0
  seen = .false.
  n_end = -1
  names = function_names()
  call get_environment_variable('RICEMATH_HT_CONV_RESULTS', length=length)
  if (length == 0) then
    write (error_unit, '(a)') 'replay: RICEMATH_HT_CONV_RESULTS is not set'
    error stop 2
  end if
  allocate (character(len=length) :: path)
  call get_environment_variable('RICEMATH_HT_CONV_RESULTS', path)
  open (newunit=unit, file=path, status='old', action='read', iostat=ios)
  if (ios /= 0) then
    write (error_unit, '(2a)') 'replay: cannot open ', path
    error stop 2
  end if
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) n_end
    else if (line(1:2) == 'R' // char(9)) then
      call check_row(trim(line), ok, k)
      if (k > 0) rows(k) = rows(k) + 1
      if (.not. ok) then
        differences = differences + 1
        if (differences <= 10) write (error_unit, '(2a)') 'difference: ', trim(line(1:120))
      end if
    end if
  end do
  close (unit)
  ok = differences == 0
  if (rows(1) + rows(2) /= n_end) then
    write (error_unit, '(a,3i8)') 'row count differs from END', rows, n_end
    ok = .false.
  end if
  if (rows(1) /= rows(2) .or. rows(1) < 1000) then
    write (error_unit, '(a,2i8)') 'f64 and f32 row counts', rows
    ok = .false.
  end if
  ! The results file holds the functions of the fixtures (31); errors.f90 covers all of them.
  i = count(seen(:, 1))
  if (i < 31 .or. any(seen(:, 1) .neqv. seen(:, 2))) then
    write (error_unit, '(a,i0)') 'functions replayed in both precisions: ', i
    ok = .false.
  end if
  if (.not. ok) error stop 1
  write (*, '(a,i0,a,i0,a)') 'replay ok: ', rows(1), ' f64 rows, ', rows(2), ' f32 rows'

contains

  subroutine check_row(row, good, precision)
    character(len=*), intent(in) :: row
    logical, intent(out) :: good
    integer, intent(out) :: precision
    character(len=256) :: fields(8)
    character(len=64) :: name
    integer :: nf, p, q, status, oor, n, j
    real(c_double) :: v(8), value
    type(htconv_error_detail) :: detail
    logical :: found
    integer(int64) :: bits

    good = .false.
    precision = 0
    nf = 0
    p = 1
    do while (nf < 8)
      q = index(row(p:), char(9))
      nf = nf + 1
      if (q == 0) then
        fields(nf) = row(p:)
        exit
      end if
      fields(nf) = row(p:p + q - 2)
      p = p + q
    end do
    if (nf /= 8) return
    if (trim(fields(2)) == 'f64') precision = 1
    if (trim(fields(2)) == 'f32') precision = 2
    if (precision == 0) return
    name = fields(3)
    n = arity(name)
    if (n < 0) return
    p = 1
    do j = 1, n
      q = index(fields(5)(p:), ',')
      if (j < n) then
        v(j) = hex_real(fields(5)(p:p + q - 2))
        p = p + q
      else
        v(j) = hex_real(fields(5)(p:))
      end if
    end do
    call call_by_name(name, precision == 2, v(1:n), value, oor, status, detail, found)
    if (.not. found) return
    do j = 1, n_functions
      if (names(j) == name) seen(j, precision) = .true.
    end do
    read (fields(6), *) j
    if (status /= j) return
    if (status == 0) then
      p = index(fields(7), ',')
      read (fields(7)(1:p - 1), '(z16)') bits
      if (transfer(value, 0_int64) /= bits) return
      if (oor /= nint(hex_real(fields(7)(p + 1:)))) return
    else
      if (trim(fields(8)) == '-') then
        if (htconv_detail_field(detail) /= '') return
      else
        if (htconv_detail_field(detail) /= trim(fields(8))) return
      end if
    end if
    good = .true.
  end subroutine check_row

  function hex_real(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    integer(int64) :: bits
    read (text, '(z16)') bits
    x = transfer(bits, 0.0_c_double)
  end function hex_real

end program replay
