! Example: the Nusselt number of turbulent pipe flow (Dittus-Boelter), then a bad input.
program nusselt
  use, intrinsic :: iso_c_binding
  use ricemath_htconv
  implicit none
  type(htconv_estimate) :: est
  type(htconv_error_detail) :: detail
  integer(c_int32_t) :: status

  call dittus_boelter_nusselt(50000.0_c_double, 7.0_c_double, 0_c_int32_t, est, status)
  write (*, '(a, f10.4)') 'Nusselt number: ', est%value
  write (*, '(a, i0)') 'Outside the validity range: ', est%out_of_range
  call dittus_boelter_nusselt(-5.0_c_double, 7.0_c_double, 0_c_int32_t, est, status, detail)
  write (*, '(a, i0, 2a)') 'Error, status ', status, ', input ', htconv_detail_field(detail)
end program nusselt
