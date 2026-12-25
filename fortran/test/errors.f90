! Errors: input that the C library rejects gives a status and a detail; the process goes on.
! Values: one hand-computed correlation and one call of every function.
program errors
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: error_unit
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_htconv
  use replay_dispatch
  implicit none
  integer :: failures, i
  character(len=64) :: names(n_functions)
  real(c_double) :: v(8), value, expected
  integer(c_int32_t) :: status, oor
  type(htconv_error_detail) :: detail
  type(htconv_estimate) :: est
  logical :: found

  failures = 0
  names = function_names()

  ! Given NaN inputs, when each function is called in both precisions, then the status is an
  ! error of kind 1 to 3, the field name is set, and the next call still runs.
  v = ieee_value(1.0_c_double, ieee_quiet_nan)
  do i = 1, n_functions
    call call_by_name(names(i), .false., v(1:arity(names(i))), value, oor, status, detail, found)
    call expect(found .and. status /= 0, trim(names(i)) // ' rejects NaN')
    call expect(htconv_error_kind(status) >= 1 .and. htconv_error_kind(status) <= 3, &
                trim(names(i)) // ' error kind')
    call expect(len(htconv_detail_field(detail)) > 0, trim(names(i)) // ' names the field')
    call call_by_name(names(i), .true., v(1:arity(names(i))), value, oor, status, detail, found)
    call expect(found .and. status /= 0, trim(names(i)) // '_f32 rejects NaN')
  end do

  ! Given a negative Reynolds number, then the status says invalid input on argument 1.
  call dittus_boelter_nusselt(-1.0_c_double, 0.7_c_double, HTCONV_HEAT_FLOW_TO_FLUID, &
                              est, status, detail)
  call expect(status == 1 + 256 * 1, 'status code of argument position')
  call expect(htconv_error_kind_name(status) == 'invalid_input', 'kind name')
  call expect(htconv_detail_field(detail) == 're', 'field name re')
  call expect(len(htconv_detail_reason(detail)) > 0, 'reason text')

  ! Given the detail argument is left out, then the call still reports the status.
  call dittus_boelter_nusselt(-1.0_c_double, 0.7_c_double, HTCONV_HEAT_FLOW_TO_FLUID, est, status)
  call expect(status /= 0, 'status without detail')

  ! Given a valid call, then the value is the formula Nu = 0.023 Re^0.8 Pr^0.4 (heating).
  call dittus_boelter_nusselt(1.0e4_c_double, 0.7_c_double, HTCONV_HEAT_FLOW_TO_FLUID, &
                              est, status, detail)
  expected = 0.023_c_double * 1.0e4_c_double**0.8_c_double * 0.7_c_double**0.4_c_double
  call expect(status == HTCONV_OK, 'valid call status')
  call expect(abs(est%value - expected) <= 1.0e-12_c_double * expected, 'dittus_boelter value')
  call expect(est%out_of_range == 0, 'inside the validity range')

  ! Given a call outside the validity range, then the value is returned with a range flag.
  call dittus_boelter_nusselt(10.0_c_double, 0.7_c_double, HTCONV_HEAT_FLOW_TO_FLUID, &
                              est, status, detail)
  call expect(status == 0 .and. est%out_of_range /= 0, 'range flag outside validity')

  ! Given the Zuber constant (no input, so no invalid input exists), then it is pi/24 in both
  ! precisions (the value of tests/data/phase_change/phase_change.tsv, 0.1308996938995747).
  expected = acos(-1.0_c_double) / 24.0_c_double
  call expect(abs(zuber_large_plate_constant() - expected) <= 1.0e-15_c_double, &
              'zuber_large_plate_constant value')
  call expect(abs(real(zuber_large_plate_constant_f32(), c_double) - expected) <= 1.0e-6_c_double, &
              'zuber_large_plate_constant_f32 value')

  ! Given the library, then it has a version text.
  call expect(len(htconv_version()) > 0, 'version text')

  ! Given one case for every function, the call returns a status of the table and no stop.
  do i = 1, n_functions
    v = 1.0_c_double
    v(1) = 1.0e5_c_double
    call call_by_name(names(i), .false., v(1:arity(names(i))), value, oor, status, detail, found)
    call expect(found .and. htconv_error_kind(status) <= 6, trim(names(i)) // ' returns a status')
  end do

  if (failures /= 0) error stop 1
  write (*, '(a)') 'errors ok'

contains

  subroutine expect(condition, label)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: label
    if (.not. condition) then
      failures = failures + 1
      write (error_unit, '(2a)') 'FAILED: ', label
    end if
  end subroutine expect

end program errors
