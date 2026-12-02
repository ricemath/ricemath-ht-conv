//go:build cgo

package htconvcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm
#include "ricemath_htconv.h"
*/
import "C"

import (
	"fmt"
	"strings"

	htconv "github.com/ricemath/ricemath-ht-conv-rust/go"
)

// enumCode keeps an out-of-domain Go enum invalid even if it exceeds int32.
func enumCode(value int) C.int32_t {
	if value != 0 && value != 1 {
		return -1
	}
	return C.int32_t(value)
}

func result[T htconv.Float](value T, flag, code C.int32_t, detail *C.rm_htconv_error_detail, names string) (htconv.Estimate[T], error) {
	if code != C.RM_HTCONV_OK {
		return htconv.Estimate[T]{}, statusError(int32(code), C.GoString(&detail.field[0]), C.GoString(&detail.reason[0]), names)
	}
	ranges := [...]string{"", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"}
	if flag < 0 || int(flag) >= len(ranges) {
		return htconv.Estimate[T]{}, fmt.Errorf("cgo: unknown range code %d", flag)
	}
	return htconv.Estimate[T]{Value: value, OutOfRange: ranges[flag]}, nil
}

func statusError(code int32, field, reason, names string) error {
	if field == "" {
		pos, args := int(code>>8)-1, strings.Fields(names)
		if pos >= 0 && pos < len(args) {
			field = args[pos]
		}
	}
	switch code & 255 {
	case C.RM_HTCONV_INVALID_INPUT:
		return &htconv.InvalidInputError{Name: field, Reason: reason}
	case C.RM_HTCONV_NO_VALUE:
		return &htconv.NoValueError{Reason: reason}
	case C.RM_HTCONV_OUT_OF_RANGE:
		return &htconv.OutOfRangeError{Name: field}
	default:
		return fmt.Errorf("cgo: %s status %d: %s", C.GoString(C.rm_htconv_error_kind_name(C.int32_t(code))), code, reason)
	}
}

// DittusBoelterNusselt calls the Rust dittus_boelter_nusselt correlation in float64.
func DittusBoelterNusselt(re float64, pr float64, heatFlow htconv.HeatFlow) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_dittus_boelter_nusselt(C.double(re), C.double(pr), enumCode(int(heatFlow)), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr heat_flow")
}

// DittusBoelterNusseltF32 calls the Rust dittus_boelter_nusselt correlation in float32.
func DittusBoelterNusseltF32(re float32, pr float32, heatFlow htconv.HeatFlow) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_dittus_boelter_nusselt_f32(C.float(re), C.float(pr), enumCode(int(heatFlow)), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr heat_flow")
}

// GnielinskiNusselt calls the Rust gnielinski_nusselt correlation in float64.
func GnielinskiNusselt(re float64, pr float64, fd float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_gnielinski_nusselt(C.double(re), C.double(pr), C.double(fd), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr fd")
}

// GnielinskiNusseltF32 calls the Rust gnielinski_nusselt correlation in float32.
func GnielinskiNusseltF32(re float32, pr float32, fd float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_gnielinski_nusselt_f32(C.float(re), C.float(pr), C.float(fd), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr fd")
}

// PetukhovFrictionFactor calls the Rust petukhov_friction_factor correlation in float64.
func PetukhovFrictionFactor(re float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_petukhov_friction_factor(C.double(re), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re")
}

// PetukhovFrictionFactorF32 calls the Rust petukhov_friction_factor correlation in float32.
func PetukhovFrictionFactorF32(re float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_petukhov_friction_factor_f32(C.float(re), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re")
}

// SiederTateTurbulentNusselt calls the Rust sieder_tate_turbulent_nusselt correlation in float64.
func SiederTateTurbulentNusselt(re float64, pr float64, viscosityRatio float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_sieder_tate_turbulent_nusselt(C.double(re), C.double(pr), C.double(viscosityRatio), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr viscosity_ratio")
}

// SiederTateTurbulentNusseltF32 calls the Rust sieder_tate_turbulent_nusselt correlation in float32.
func SiederTateTurbulentNusseltF32(re float32, pr float32, viscosityRatio float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_sieder_tate_turbulent_nusselt_f32(C.float(re), C.float(pr), C.float(viscosityRatio), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr viscosity_ratio")
}

// ColburnNusselt calls the Rust colburn_nusselt correlation in float64.
func ColburnNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_colburn_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// ColburnNusseltF32 calls the Rust colburn_nusselt correlation in float32.
func ColburnNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_colburn_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// PetukhovNusselt calls the Rust petukhov_nusselt correlation in float64.
func PetukhovNusselt(re float64, pr float64, fd float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_petukhov_nusselt(C.double(re), C.double(pr), C.double(fd), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr fd")
}

// PetukhovNusseltF32 calls the Rust petukhov_nusselt correlation in float32.
func PetukhovNusseltF32(re float32, pr float32, fd float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_petukhov_nusselt_f32(C.float(re), C.float(pr), C.float(fd), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr fd")
}

// HausenNusselt calls the Rust hausen_nusselt correlation in float64.
func HausenNusselt(re float64, pr float64, dOverL float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_hausen_nusselt(C.double(re), C.double(pr), C.double(dOverL), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr d_over_l")
}

// HausenNusseltF32 calls the Rust hausen_nusselt correlation in float32.
func HausenNusseltF32(re float32, pr float32, dOverL float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_hausen_nusselt_f32(C.float(re), C.float(pr), C.float(dOverL), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr d_over_l")
}

// SiederTateLaminarNusselt calls the Rust sieder_tate_laminar_nusselt correlation in float64.
func SiederTateLaminarNusselt(re float64, pr float64, dOverL float64, viscosityRatio float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_sieder_tate_laminar_nusselt(C.double(re), C.double(pr), C.double(dOverL), C.double(viscosityRatio), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr d_over_l viscosity_ratio")
}

// SiederTateLaminarNusseltF32 calls the Rust sieder_tate_laminar_nusselt correlation in float32.
func SiederTateLaminarNusseltF32(re float32, pr float32, dOverL float32, viscosityRatio float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_sieder_tate_laminar_nusselt_f32(C.float(re), C.float(pr), C.float(dOverL), C.float(viscosityRatio), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr d_over_l viscosity_ratio")
}

// FlatPlateLaminarLocalNusselt calls the Rust flat_plate_laminar_local_nusselt correlation in float64.
func FlatPlateLaminarLocalNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_laminar_local_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateLaminarLocalNusseltF32 calls the Rust flat_plate_laminar_local_nusselt correlation in float32.
func FlatPlateLaminarLocalNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_laminar_local_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateLaminarAverageNusselt calls the Rust flat_plate_laminar_average_nusselt correlation in float64.
func FlatPlateLaminarAverageNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_laminar_average_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateLaminarAverageNusseltF32 calls the Rust flat_plate_laminar_average_nusselt correlation in float32.
func FlatPlateLaminarAverageNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_laminar_average_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateTurbulentLocalNusselt calls the Rust flat_plate_turbulent_local_nusselt correlation in float64.
func FlatPlateTurbulentLocalNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_turbulent_local_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateTurbulentLocalNusseltF32 calls the Rust flat_plate_turbulent_local_nusselt correlation in float32.
func FlatPlateTurbulentLocalNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_turbulent_local_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// FlatPlateMixedAverageNusselt calls the Rust flat_plate_mixed_average_nusselt correlation in float64.
func FlatPlateMixedAverageNusselt(re float64, pr float64, reC float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_mixed_average_nusselt(C.double(re), C.double(pr), C.double(reC), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr re_c")
}

// FlatPlateMixedAverageNusseltF32 calls the Rust flat_plate_mixed_average_nusselt correlation in float32.
func FlatPlateMixedAverageNusseltF32(re float32, pr float32, reC float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_flat_plate_mixed_average_nusselt_f32(C.float(re), C.float(pr), C.float(reC), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr re_c")
}

// ChurchillOzoeFlatPlateLocalNusselt calls the Rust churchill_ozoe_flat_plate_local_nusselt correlation in float64.
func ChurchillOzoeFlatPlateLocalNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_ozoe_flat_plate_local_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// ChurchillOzoeFlatPlateLocalNusseltF32 calls the Rust churchill_ozoe_flat_plate_local_nusselt correlation in float32.
func ChurchillOzoeFlatPlateLocalNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// ChurchillBernsteinCylinderNusselt calls the Rust churchill_bernstein_cylinder_nusselt correlation in float64.
func ChurchillBernsteinCylinderNusselt(re float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_bernstein_cylinder_nusselt(C.double(re), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr")
}

// ChurchillBernsteinCylinderNusseltF32 calls the Rust churchill_bernstein_cylinder_nusselt correlation in float32.
func ChurchillBernsteinCylinderNusseltF32(re float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_bernstein_cylinder_nusselt_f32(C.float(re), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr")
}

// ZukauskasCylinderNusselt calls the Rust zukauskas_cylinder_nusselt correlation in float64.
func ZukauskasCylinderNusselt(re float64, pr float64, prWall float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_cylinder_nusselt(C.double(re), C.double(pr), C.double(prWall), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr pr_wall")
}

// ZukauskasCylinderNusseltF32 calls the Rust zukauskas_cylinder_nusselt correlation in float32.
func ZukauskasCylinderNusseltF32(re float32, pr float32, prWall float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_cylinder_nusselt_f32(C.float(re), C.float(pr), C.float(prWall), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr pr_wall")
}

// WhitakerSphereNusselt calls the Rust whitaker_sphere_nusselt correlation in float64.
func WhitakerSphereNusselt(re float64, pr float64, viscosityRatio float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_whitaker_sphere_nusselt(C.double(re), C.double(pr), C.double(viscosityRatio), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "re pr viscosity_ratio")
}

// WhitakerSphereNusseltF32 calls the Rust whitaker_sphere_nusselt correlation in float32.
func WhitakerSphereNusseltF32(re float32, pr float32, viscosityRatio float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_whitaker_sphere_nusselt_f32(C.float(re), C.float(pr), C.float(viscosityRatio), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "re pr viscosity_ratio")
}

// ChurchillChuVerticalPlateNusselt calls the Rust churchill_chu_vertical_plate_nusselt correlation in float64.
func ChurchillChuVerticalPlateNusselt(ra float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_vertical_plate_nusselt(C.double(ra), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillChuVerticalPlateNusseltF32 calls the Rust churchill_chu_vertical_plate_nusselt correlation in float32.
func ChurchillChuVerticalPlateNusseltF32(ra float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_vertical_plate_nusselt_f32(C.float(ra), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillChuVerticalPlateLaminarNusselt calls the Rust churchill_chu_vertical_plate_laminar_nusselt correlation in float64.
func ChurchillChuVerticalPlateLaminarNusselt(ra float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(C.double(ra), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillChuVerticalPlateLaminarNusseltF32 calls the Rust churchill_chu_vertical_plate_laminar_nusselt correlation in float32.
func ChurchillChuVerticalPlateLaminarNusseltF32(ra float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(C.float(ra), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillChuHorizontalCylinderNusselt calls the Rust churchill_chu_horizontal_cylinder_nusselt correlation in float64.
func ChurchillChuHorizontalCylinderNusselt(ra float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_horizontal_cylinder_nusselt(C.double(ra), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillChuHorizontalCylinderNusseltF32 calls the Rust churchill_chu_horizontal_cylinder_nusselt correlation in float32.
func ChurchillChuHorizontalCylinderNusseltF32(ra float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(C.float(ra), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillSphereNaturalNusselt calls the Rust churchill_sphere_natural_nusselt correlation in float64.
func ChurchillSphereNaturalNusselt(ra float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_sphere_natural_nusselt(C.double(ra), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr")
}

// ChurchillSphereNaturalNusseltF32 calls the Rust churchill_sphere_natural_nusselt correlation in float32.
func ChurchillSphereNaturalNusseltF32(ra float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_churchill_sphere_natural_nusselt_f32(C.float(ra), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr")
}

// HorizontalPlateUpperHotNusselt calls the Rust horizontal_plate_upper_hot_nusselt correlation in float64.
func HorizontalPlateUpperHotNusselt(ra float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_horizontal_plate_upper_hot_nusselt(C.double(ra), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra")
}

// HorizontalPlateUpperHotNusseltF32 calls the Rust horizontal_plate_upper_hot_nusselt correlation in float32.
func HorizontalPlateUpperHotNusseltF32(ra float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_horizontal_plate_upper_hot_nusselt_f32(C.float(ra), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra")
}

// HorizontalPlateLowerHotNusselt calls the Rust horizontal_plate_lower_hot_nusselt correlation in float64.
func HorizontalPlateLowerHotNusselt(ra float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_horizontal_plate_lower_hot_nusselt(C.double(ra), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra")
}

// HorizontalPlateLowerHotNusseltF32 calls the Rust horizontal_plate_lower_hot_nusselt correlation in float32.
func HorizontalPlateLowerHotNusseltF32(ra float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_horizontal_plate_lower_hot_nusselt_f32(C.float(ra), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra")
}

// HollandsHorizontalEnclosureNusselt calls the Rust hollands_horizontal_enclosure_nusselt correlation in float64.
func HollandsHorizontalEnclosureNusselt(ra float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_hollands_horizontal_enclosure_nusselt(C.double(ra), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra")
}

// HollandsHorizontalEnclosureNusseltF32 calls the Rust hollands_horizontal_enclosure_nusselt correlation in float32.
func HollandsHorizontalEnclosureNusseltF32(ra float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_hollands_horizontal_enclosure_nusselt_f32(C.float(ra), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra")
}

// GlobeDropkinHorizontalEnclosureNusselt calls the Rust globe_dropkin_horizontal_enclosure_nusselt correlation in float64.
func GlobeDropkinHorizontalEnclosureNusselt(ra float64, pr float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(C.double(ra), C.double(pr), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr")
}

// GlobeDropkinHorizontalEnclosureNusseltF32 calls the Rust globe_dropkin_horizontal_enclosure_nusselt correlation in float32.
func GlobeDropkinHorizontalEnclosureNusseltF32(ra float32, pr float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(C.float(ra), C.float(pr), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr")
}

// CattonVerticalEnclosureNusselt calls the Rust catton_vertical_enclosure_nusselt correlation in float64.
func CattonVerticalEnclosureNusselt(ra float64, pr float64, hOverL float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_catton_vertical_enclosure_nusselt(C.double(ra), C.double(pr), C.double(hOverL), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr h_over_l")
}

// CattonVerticalEnclosureNusseltF32 calls the Rust catton_vertical_enclosure_nusselt correlation in float32.
func CattonVerticalEnclosureNusseltF32(ra float32, pr float32, hOverL float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_catton_vertical_enclosure_nusselt_f32(C.float(ra), C.float(pr), C.float(hOverL), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr h_over_l")
}

// MacgregorEmeryVerticalEnclosureNusselt calls the Rust macgregor_emery_vertical_enclosure_nusselt correlation in float64.
func MacgregorEmeryVerticalEnclosureNusselt(ra float64, pr float64, hOverL float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_macgregor_emery_vertical_enclosure_nusselt(C.double(ra), C.double(pr), C.double(hOverL), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr h_over_l")
}

// MacgregorEmeryVerticalEnclosureNusseltF32 calls the Rust macgregor_emery_vertical_enclosure_nusselt correlation in float32.
func MacgregorEmeryVerticalEnclosureNusseltF32(ra float32, pr float32, hOverL float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(C.float(ra), C.float(pr), C.float(hOverL), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr h_over_l")
}

// ConcentricCylindersConductivityRatio calls the Rust concentric_cylinders_conductivity_ratio correlation in float64.
func ConcentricCylindersConductivityRatio(ra float64, pr float64, diameterRatio float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_concentric_cylinders_conductivity_ratio(C.double(ra), C.double(pr), C.double(diameterRatio), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr diameter_ratio")
}

// ConcentricCylindersConductivityRatioF32 calls the Rust concentric_cylinders_conductivity_ratio correlation in float32.
func ConcentricCylindersConductivityRatioF32(ra float32, pr float32, diameterRatio float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_concentric_cylinders_conductivity_ratio_f32(C.float(ra), C.float(pr), C.float(diameterRatio), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr diameter_ratio")
}

// ConcentricSpheresConductivityRatio calls the Rust concentric_spheres_conductivity_ratio correlation in float64.
func ConcentricSpheresConductivityRatio(ra float64, pr float64, diameterRatio float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_concentric_spheres_conductivity_ratio(C.double(ra), C.double(pr), C.double(diameterRatio), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "ra pr diameter_ratio")
}

// ConcentricSpheresConductivityRatioF32 calls the Rust concentric_spheres_conductivity_ratio correlation in float32.
func ConcentricSpheresConductivityRatioF32(ra float32, pr float32, diameterRatio float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_concentric_spheres_conductivity_ratio_f32(C.float(ra), C.float(pr), C.float(diameterRatio), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "ra pr diameter_ratio")
}

// ZukauskasTubeBankNusselt calls the Rust zukauskas_tube_bank_nusselt correlation in float64.
func ZukauskasTubeBankNusselt(layout htconv.TubeLayout, re float64, pr float64, prWall float64, stOverSl float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_tube_bank_nusselt(enumCode(int(layout)), C.double(re), C.double(pr), C.double(prWall), C.double(stOverSl), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "layout re pr pr_wall st_over_sl")
}

// ZukauskasTubeBankNusseltF32 calls the Rust zukauskas_tube_bank_nusselt correlation in float32.
func ZukauskasTubeBankNusseltF32(layout htconv.TubeLayout, re float32, pr float32, prWall float32, stOverSl float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_tube_bank_nusselt_f32(enumCode(int(layout)), C.float(re), C.float(pr), C.float(prWall), C.float(stOverSl), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "layout re pr pr_wall st_over_sl")
}

// ZukauskasRowCorrection calls the Rust zukauskas_row_correction correlation in float64.
func ZukauskasRowCorrection(layout htconv.TubeLayout, rows uint32) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_row_correction(enumCode(int(layout)), C.uint32_t(rows), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "layout rows")
}

// ZukauskasRowCorrectionF32 calls the Rust zukauskas_row_correction correlation in float32.
func ZukauskasRowCorrectionF32(layout htconv.TubeLayout, rows uint32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_zukauskas_row_correction_f32(enumCode(int(layout)), C.uint32_t(rows), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "layout rows")
}

// TubeBankMaxVelocityRatio calls the Rust tube_bank_max_velocity_ratio correlation in float64.
func TubeBankMaxVelocityRatio(layout htconv.TubeLayout, stOverD float64, slOverD float64) (htconv.Estimate[float64], error) {
	var out C.rm_htconv_estimate
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_tube_bank_max_velocity_ratio(enumCode(int(layout)), C.double(stOverD), C.double(slOverD), &out, &detail)
	return result(float64(out.value), out.out_of_range, code, &detail, "layout st_over_d sl_over_d")
}

// TubeBankMaxVelocityRatioF32 calls the Rust tube_bank_max_velocity_ratio correlation in float32.
func TubeBankMaxVelocityRatioF32(layout htconv.TubeLayout, stOverD float32, slOverD float32) (htconv.Estimate[float32], error) {
	var out C.rm_htconv_estimate_f32
	var detail C.rm_htconv_error_detail
	code := C.rm_htconv_tube_bank_max_velocity_ratio_f32(enumCode(int(layout)), C.float(stOverD), C.float(slOverD), &out, &detail)
	return result(float32(out.value), out.out_of_range, code, &detail, "layout st_over_d sl_over_d")
}
