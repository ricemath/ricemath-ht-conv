# Worked examples

Each example below is a task from daily design work. The inputs are dimensionless numbers, so they have no unit.

## Estimate heat transfer of water in a tube

Water flows in a smooth tube with a Reynolds number of 20 000 (no unit). The Prandtl number of the water is 5 (no unit). The wall heats the water, so the heat flows to the fluid.

```rust
use ricemath_ht_conv::{HeatFlow, dittus_boelter_nusselt};

fn main() {
    let nu = dittus_boelter_nusselt(20000.0_f64, 5.0, HeatFlow::ToFluid).unwrap();
    println!("Nu = {:.1}", nu.value);
}
```

```python
from pyrmathhtconv import HeatFlow, dittus_boelter_nusselt

nu = dittus_boelter_nusselt(20000.0, 5.0, HeatFlow.TO_FLUID)
print(f"Nu = {nu.value:.1f}")
```

```text
Nu = 120.8
```

The Nusselt number of 120.8 (no unit) means the water moves heat about 120 times better than still water would.

## Estimate heat transfer of air over a flat plate

Air flows over a flat plate with a Reynolds number of 1 000 000 (no unit). The Prandtl number of air is 0.7 (no unit). The flow is turbulent across the whole plate.

```rust
use ricemath_ht_conv::flat_plate_turbulent_local_nusselt;

fn main() {
    let nu = flat_plate_turbulent_local_nusselt(1e6_f64, 0.7).unwrap();
    println!("Nu = {:.1}", nu.value);
}
```

```python
from pyrmathhtconv import flat_plate_turbulent_local_nusselt

nu = flat_plate_turbulent_local_nusselt(1e6, 0.7)
print(f"Nu = {nu.value:.1f}")
```

```text
Nu = 1658.3
```

The result of 1658.3 (no unit) is the local Nusselt number at the point where the Reynolds number is 1 000 000. It tells the designer how strongly the air carries heat away at that point.

## Estimate heat transfer from a tall hot wall in still air

A tall hot wall stands in still air. Its Rayleigh number is 1 000 000 (no unit), and the Prandtl number of air is 0.7 (no unit). The air rises along the wall by natural convection.

```rust
use ricemath_ht_conv::churchill_chu_vertical_plate_nusselt;

fn main() {
    let nu = churchill_chu_vertical_plate_nusselt(1e6_f64, 0.7).unwrap();
    println!("Nu = {:.1}", nu.value);
}
```

```python
from pyrmathhtconv import churchill_chu_vertical_plate_nusselt

nu = churchill_chu_vertical_plate_nusselt(1e6, 0.7)
print(f"Nu = {nu.value:.1f}")
```

```text
Nu = 16.5
```

The result of 16.5 (no unit) means the rising air carries heat about 16.5 times as well as still air would. A designer uses it to size a cooler or a heater on the wall.
