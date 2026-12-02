package htconv

import (
 "errors"
 "math"
 "testing"
)

func plateCases[T Float]() []struct {
 name string
 call func(T,T,T)(Estimate[T],error)
 counts [4]int
} {
 return []struct {
  name string
  call func(T,T,T)(Estimate[T],error)
  counts [4]int
 }{
  {"flat_plate_laminar_local_nusselt",func(r,p,_ T)(Estimate[T],error){return FlatPlateLaminarLocalNusselt(r,p)},[4]int{44,8,20,24}},
  {"flat_plate_laminar_average_nusselt",func(r,p,_ T)(Estimate[T],error){return FlatPlateLaminarAverageNusselt(r,p)},[4]int{44,8,20,24}},
  {"flat_plate_turbulent_local_nusselt",func(r,p,_ T)(Estimate[T],error){return FlatPlateTurbulentLocalNusselt(r,p)},[4]int{50,8,30,0}},
  {"flat_plate_mixed_average_nusselt",FlatPlateMixedAverageNusselt[T],[4]int{162,57,71,0}},
  {"churchill_ozoe_flat_plate_local_nusselt",func(r,p,_ T)(Estimate[T],error){return ChurchillOzoeFlatPlateLocalNusselt(r,p)},[4]int{33,8,14,25}},
 }
}

// Given both float widths, when fixtures replay, then values, errors and flags match.
func TestChurchillOzoeFlatPlateLocalNusseltReplay(t *testing.T) {
 plateReplay[float64](t)
 plateReplay[float32](t)
}

func plateReplay[T Float](t *testing.T) {
 t.Helper()
 for _, tc := range plateCases[T]() {
  r := replay(t,tc.name,func(_ string,a []T)(Estimate[T],error){
   v := [3]T{}; copy(v[:],a)
   return tc.call(v[0],v[1],v[2])
  })
  if got := [4]int{r.rows,r.errorRows,r.flaggedRows,r.xRows}; got != tc.counts { t.Errorf("%s counts %v, want %v",tc.name,got,tc.counts) }
 }
}

// Given laminar inputs, when local and average formulas run, then average is twice local.
func TestFlatPlateLaminarAverageNusseltMeanIsTwiceLocal(t *testing.T) {
 for _, a := range [][2]float64{{1e3,0.7},{1e4,2},{5e5,60}} {
  l,el := FlatPlateLaminarLocalNusselt(a[0],a[1]); m,em := FlatPlateLaminarAverageNusselt(a[0],a[1])
  if el != nil || em != nil || math.Abs(m.Value/l.Value-2)>2e-12 { t.Fatalf("%v: %v %v %v %v",a,l,m,el,em) }
 }
}

// Given transition Reynolds, when the mixed formula runs, then it equals the laminar mean.
func TestFlatPlateMixedAverageNusseltAtTransitionIsLaminarMean(t *testing.T) {
 m,em := FlatPlateMixedAverageNusselt(5e5,2,5e5); l,el := FlatPlateLaminarAverageNusselt(5e5,2)
 if em != nil || el != nil || math.Abs(m.Value/l.Value-1)>1e-9 { t.Fatalf("%v %v %v %v",m,l,em,el) }
}

// Given a decade of Reynolds, when turbulent local runs, then it scales with Re^0.8.
func TestFlatPlateTurbulentLocalNusseltScalesWithReToFourFifths(t *testing.T) {
 l,el := FlatPlateTurbulentLocalNusselt(1e6,2); h,eh := FlatPlateTurbulentLocalNusselt(1e7,2)
 want := math.Pow(10,0.8)
 if el != nil || eh != nil || math.Abs(h.Value/l.Value-want)>1e-12*want { t.Fatalf("%v %v %v %v",l,h,el,eh) }
}

// Given large Prandtl, when Churchill-Ozoe runs, then its laminar coefficient limit holds.
func TestChurchillOzoeFlatPlateLocalNusseltLargePrandtlLimit(t *testing.T) {
 c,ec := ChurchillOzoeFlatPlateLocalNusselt(1e4,1e4); l,el := FlatPlateLaminarLocalNusselt(1e4,1e4)
 want := 0.3387/0.332
 if ec != nil || el != nil || math.Abs(c.Value/l.Value-want)>1e-3*want { t.Fatalf("%v %v %v %v",c,l,ec,el) }
}

// Given Reynolds far below transition, when mixed runs, then no positive value exists.
func TestFlatPlateMixedAverageNusseltFarBelowTransitionHasNoValue(t *testing.T) {
 _,err := FlatPlateMixedAverageNusselt(1e4,1,5e5)
 if !errors.Is(err,ErrNoValue) { t.Fatal(err) }
}

// Given rounded inputs, when both precisions run, then results agree within 32 f32 eps.
func TestFlatPlateLaminarLocalNusseltF32AgreesWithF64(t *testing.T) {
 single,double := plateCases[float32](),plateCases[float64]()
 for _,a := range [][3]float32{{5e5,0.7,5e5},{2e6,7,3e5}} {
  for i,tc := range single {
   s,es := tc.call(a[0],a[1],a[2]); d,ed := double[i].call(float64(a[0]),float64(a[1]),float64(a[2]))
   if es != nil || ed != nil || math.Abs(float64(s.Value)-d.Value)>32*float64(epsilon[float32]())*d.Value { t.Fatalf("%s: %v %v %v %v",tc.name,s,d,es,ed) }
  }
 }
}

// Given several invalid inputs, when mixed runs, then the first argument error wins.
func TestFlatPlateMixedAverageNusseltInputsAreCheckedInArgumentOrder(t *testing.T) {
 for i,a := range [][3]float64{{-1,math.NaN(),0},{5e5,math.NaN(),0},{5e5,1,0}} {
  _,err := FlatPlateMixedAverageNusselt(a[0],a[1],a[2]); var invalid *InvalidInputError
  if !errors.As(err,&invalid) || invalid.Name != []string{"re","pr","re_c"}[i] { t.Fatalf("%v: %v",a,err) }
 }
}
