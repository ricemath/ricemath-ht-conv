! Tests of the measured generics: the reference table, correlations, exact inputs, errors,
! limit notes and jumps. The path of tests/data/uncertain_reference.tsv is in
! RICEMATH_HT_CONV_UNCERTAIN_REF. The measured calls go through call_measured of replay_dispatch.
program uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64, error_unit
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf
  use ricemath_htconv
  use replay_dispatch
  implicit none
  integer :: failures

  failures = 0
  call plain_generic_kept()
  call reference_table()
  call correlations()
  call errors_and_notes()
  call jumps()
  if (failures /= 0) error stop 1
  write (*, '(a)') 'uncertain ok'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      write (error_unit, '(2a)') 'failed: ', what
    end if
  end subroutine check

  function close_to(a, b) result(ok)
    real(c_double), intent(in) :: a, b
    logical :: ok
    ok = abs(a - b) <= 1.0e-9_c_double * abs(b) + 1.0e-12_c_double
  end function close_to

  !> The original specific procedures stay reachable by the generic name, with the old types.
  subroutine plain_generic_kept()
    type(htconv_estimate) :: e
    type(htconv_estimate_f32) :: e32
    type(htconv_uncertain_result) :: r
    integer(c_int32_t) :: status
    call colburn_nusselt(1.0e4_c_double, 5.0_c_double, e, status)
    call check(status == 0 .and. e%value > 0.0_c_double, 'plain f64 call')
    call colburn_nusselt_f32(1.0e4_c_float, 5.0_c_float, e32, status)
    call check(status == 0 .and. e32%value > 0.0_c_float, 'plain f32 call')
    call colburn_nusselt(htconv_measured(1.0e4_c_double, 0.0_c_double), &
        htconv_measured(5.0_c_double, 0.0_c_double), r, status)
    call check(status == 0 .and. transfer(r%value, 0_int64) == transfer(e%value, 0_int64), &
        'measured nominal has the plain bits')
    call check(size(r%gradient) == 2 .and. r%std_dev == 0.0_c_double, 'exact inputs: std_dev 0')
    call check(htconv_note_text(r%note) == 'no report', 'note text of note 0')
  end subroutine plain_generic_kept

  subroutine split(row, fields, nf)
    character(len=*), intent(in) :: row
    character(len=512), intent(out) :: fields(4)
    integer, intent(out) :: nf
    integer :: p, q
    nf = 0
    p = 1
    do while (nf < 4)
      q = index(row(p:), char(9))
      nf = nf + 1
      if (q == 0) then
        fields(nf) = row(p:)
        exit
      end if
      fields(nf) = row(p:p + q - 2)
      p = p + q
    end do
  end subroutine split

  subroutine numbers(text, x, n)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: x(:)
    integer, intent(out) :: n
    integer :: p, q
    n = 0
    p = 1
    do
      q = index(text(p:), ',')
      n = n + 1
      if (q == 0) then
        read (text(p:), *) x(n)
        exit
      end if
      read (text(p:p + q - 2), *) x(n)
      p = p + q
    end do
  end subroutine numbers

  function fixed_code(variant) result(c)
    character(len=*), intent(in) :: variant
    real(c_double) :: c
    c = 0.0_c_double
    select case (variant)
    case ('from_fluid', 'staggered', 'assisting')
      c = 1.0_c_double
    end select
  end function fixed_code

  subroutine reference_table()
    character(len=4096) :: line
    character(len=512) :: f(4)
    character(len=:), allocatable :: path
    character(len=64) :: name
    integer :: unit, ios, length, nf, n, ng, rows, colon, prec, k, j
    real(c_double) :: x(8), g(8), v(8), sd(8), value, std, plain, vv, ssum
    real(c_double) :: gr(8)
    integer(c_int32_t) :: note, status, oor
    type(htconv_error_detail) :: detail
    real(c_double), allocatable :: nocorr(:, :)
    logical :: found, fixed_first

    call get_environment_variable('RICEMATH_HT_CONV_UNCERTAIN_REF', length=length)
    call check(length > 0, 'reference path is set')
    if (length == 0) return
    allocate (character(len=length) :: path)
    call get_environment_variable('RICEMATH_HT_CONV_UNCERTAIN_REF', path)
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    call check(ios == 0, 'reference file opens')
    if (ios /= 0) return
    read (unit, '(a)') line
    read (unit, '(a)') line
    rows = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(trim(line), f, nf)
      colon = index(f(1), ':')
      name = trim(f(1))
      if (colon > 0) name = f(1)(1:colon - 1)
      call numbers(f(2), x, n)
      call numbers(f(4), g, ng)
      read (f(3), *) vv
      if (arity(name) < 0) cycle
      ! The plain order: a fixed choice comes first for a tube bank, else last.
      fixed_first = index(name, 'tube_bank') > 0
      do prec = 1, 2
        v = 0.0_c_double
        sd = 0.0_c_double
        k = 0
        if (arity(name) > n) then
          if (fixed_first) then
            v(1) = fixed_code(trim(f(1)(colon + 1:)))
            v(2:n + 1) = x(1:n)
            sd(2:n + 1) = 0.01_c_double * x(1:n)
          else
            v(1:n) = x(1:n)
            sd(1:n) = 0.01_c_double * x(1:n)
            v(n + 1) = fixed_code(trim(f(1)(colon + 1:)))
          end if
        else
          v(1:n) = x(1:n)
          sd(1:n) = 0.01_c_double * x(1:n)
        end if
        j = arity(name)
        call call_by_name(name, prec == 2, v(1:j), plain, oor, status, detail, found)
        call call_measured(name, prec == 2, v(1:j), sd(1:j), nocorr, value, std, note, gr, &
            status, detail, found)
        call check(found .and. status == 0, 'measured call ok: ' // trim(f(1)))
        if (status /= 0) cycle
        if (prec == 1) then
          call check(transfer(value, 0_int64) == transfer(plain, 0_int64), &
              'nominal bits: ' // trim(f(1)))
          call check(close_to(value, vv), 'value: ' // trim(f(1)))
          ssum = 0.0_c_double
          do k = 1, n
            call check(close_to(gr(k), g(k)), &
                'gradient: ' // trim(f(1)))
            ssum = ssum + (g(k) * 0.01_c_double * x(k))**2
          end do
          if (note == 0) call check(close_to(std, sqrt(ssum)), 'std_dev: ' // trim(f(1)))
        else
          call check(abs(value - plain) <= 0.0_c_double, 'f32 nominal bits: ' // trim(f(1)))
        end if
      end do
      rows = rows + 1
    end do
    close (unit)
    call check(rows >= 100, 'reference rows replayed')
  end subroutine reference_table

  subroutine correlations()
    real(c_double), allocatable :: none(:, :), r(:, :), id(:, :), bad(:, :)
    real(c_double) :: v(2), sd(2), g(2), value, std, std_id, std_none, gr(2), expect
    integer(c_int32_t) :: note, status
    type(htconv_error_detail) :: detail
    logical :: found
    v = [1.0e4_c_double, 5.0_c_double]
    sd = [100.0_c_double, 0.05_c_double]
    call call_measured('colburn_nusselt', .false., v, sd, none, value, std_none, note, g, &
        status, detail, found)
    allocate (id(2, 2), r(2, 2), bad(3, 3))
    id = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    call call_measured('colburn_nusselt', .false., v, sd, id, value, std_id, note, g, &
        status, detail, found)
    call check(status == 0 .and. std_id == std_none, 'identity equals omitted')
    call check(close_to(std_none, sqrt((g(1) * sd(1))**2 + (g(2) * sd(2))**2)), 'variance sum')
    r = id
    r(1, 2) = 0.6_c_double
    r(2, 1) = 0.6_c_double
    call call_measured('colburn_nusselt', .false., v, sd, r, value, std, note, gr, &
        status, detail, found)
    expect = sqrt((g(1) * sd(1))**2 + (g(2) * sd(2))**2 + 2.0_c_double * 0.6_c_double * g(1) * &
        g(2) * sd(1) * sd(2))
    call check(status == 0 .and. close_to(std, expect), 'full correlation-weighted sum')
    call call_measured('colburn_nusselt', .false., v, [100.0_c_double, 0.0_c_double], r, value, &
        std, note, gr, status, detail, found)
    call check(close_to(std, abs(g(1)) * 100.0_c_double), 'partly exact input')
    call call_measured('colburn_nusselt', .false., v, [0.0_c_double, 0.0_c_double], r, value, &
        std, note, gr, status, detail, found)
    call check(status == 0 .and. std == 0.0_c_double, 'all exact: std_dev 0')
    bad = 0.0_c_double
    call call_measured('colburn_nusselt', .false., v, sd, bad, value, std, note, gr, &
        status, detail, found)
    call check(mod(status, 256) == 8 .and. htconv_detail_field(detail) == 'corr', 'wrong shape: status 8')
    r(1, 2) = 2.0_c_double
    r(2, 1) = 2.0_c_double
    call call_measured('colburn_nusselt', .false., v, sd, r, value, std, note, gr, &
        status, detail, found)
    call check(mod(status, 256) == 8, 'entry outside [-1, 1]: status 8')
  end subroutine correlations

  subroutine errors_and_notes()
    real(c_double), allocatable :: none(:, :)
    real(c_double) :: g(8), value, std
    integer(c_int32_t) :: note, status
    type(htconv_error_detail) :: detail
    logical :: found
    character(len=:), allocatable :: text
    call call_measured('colburn_nusselt', .false., [1.0e4_c_double, 5.0_c_double], &
        [-1.0_c_double, 0.0_c_double], none, value, std, note, g, status, detail, found)
    call check(mod(status, 256) == 7 .and. htconv_detail_field(detail) == 'std_dev', 'negative std_dev')
    call call_measured('colburn_nusselt', .false., [1.0e4_c_double, 5.0_c_double], &
        [0.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf)], none, value, std, note, g, &
        status, detail, found)
    call check(mod(status, 256) == 7, 'infinite std_dev')
    call call_measured('colburn_nusselt', .false., [-1.0_c_double, 5.0_c_double], &
        [0.0_c_double, 0.0_c_double], none, value, std, note, g, status, detail, found)
    call check(status /= 0 .and. mod(status, 256) /= 7 .and. len(htconv_detail_reason(detail)) > 0, &
        'nominal outside the range names the plain reason')
    call call_measured('haaland_friction_factor', .false., [4100.0_c_double, 0.001_c_double], &
        [100.0_c_double, 1.0e-5_c_double], none, value, std, note, g, status, detail, found)
    text = htconv_note_text(note)
    call check(status == 0 .and. mod(note, 256) == 1 .and. value > 0.0_c_double .and. &
        std > 0.0_c_double, 'near limit still succeeds with full results')
    call check(text == 'near_limit: input 0', 'note text names the input')
  end subroutine errors_and_notes

  subroutine jumps()
    real(c_double), allocatable :: none(:, :)
    real(c_double) :: g(8), value, std
    integer(c_int32_t) :: note, status
    type(htconv_error_detail) :: detail
    logical :: found
    ! Reynolds seam of the staggered tube bank: layout 1, re 1001 with std_dev 5.
    call call_measured('zukauskas_tube_bank_nusselt', .false., &
        [1.0_c_double, 1001.0_c_double, 0.7_c_double, 0.7_c_double, 1.5_c_double], &
        [0.0_c_double, 5.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], none, value, &
        std, note, g, status, detail, found)
    call check(found .and. status /= 0, 'a jump with no other output is an error')
    call call_measured('zukauskas_tube_bank_nusselt', .false., &
        [1.0_c_double, 1.0e4_c_double, 5.0_c_double, 5.0_c_double, 1.5_c_double], &
        [0.0_c_double, 10.0_c_double, 0.01_c_double, 0.0_c_double, 0.01_c_double], none, &
        value, std, note, g, status, detail, found)
    call check(status == 0 .and. note == 0 .and. std > 0.0_c_double, 'away from the seam')
  end subroutine jumps

end program uncertain
