import re, sys
sys.path.insert(0, "python")
import pyrmathhtconv as ht
sys.path.insert(0, "python/tests")

RE = ("re", "Reynolds number, based on the distance from the front edge.", "Must be finite and greater than 0.")
PR = ("pr", "Prandtl number at the film temperature.", "Must be finite and greater than 0.")
PE = ("pe", "Peclet number, the Reynolds number times the Prandtl number, at the bulk temperature.", "Must be finite and 0 or more. Good range: 100 to 10 000.")
XI = ("xi_over_x", "Length of the unheated start divided by the distance from the front edge.", "Must be finite, 0 or more and less than 1.")
ASP = ("aspect", "Short side of the duct divided by the long side.", "Must be finite and between 0 and 1 (both included).")
DL = ("d_over_l", "Tube diameter divided by the tube length.", "Must be finite and 0 or more.")
RE_T = ("re", "Reynolds number, based on the tube diameter.", "Must be finite and greater than 0. Good range: 2300 or less.")
RE_C = ("re", "Reynolds number, based on the cylinder diameter.", "Must be finite and greater than 0.")
PR_T = ("pr", "Prandtl number.", "Must be finite and greater than 0.")
FR_RE = ("re", "Reynolds number, based on the tube diameter.", "Must be finite and greater than 0. Good range: 4000 to 100 000 000.")
FR_RR = ("rel_roughness", "Wall roughness height divided by the tube diameter.", "Must be finite and 0 or more. Good range: 0 to 0.05.")

G_PLATE, G_CYL, G_TURB, G_LAM = ("Flow along a flat plate", "Cross flow on a cylinder or a sphere", "Turbulent flow in a tube", "Laminar flow in a tube")
F = []
def add(name, group, words, params, flagtxt, result, method, example, unit="none"):
    F.append(dict(name=name, group=group, words=words, params=params, flag=flagtxt, result=result, method=method, example=example, unit=unit))

NOUNIT = "every input has no unit."
add("churchill_ozoe_heat_flux_local_nusselt", G_PLATE, "Tells you how well heat moves at one spot of a flat plate in smooth flow when the wall gives the same heat flux everywhere. Use it for any fluid, also liquid metals.", [RE, (PR[0], PR[1], "Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.")], "The range flag `re` shows when `re` is above 500 000. The range flag `pe` shows when `re` times `pr` is below 100.", "the local Nusselt number", "Uses the Churchill and Ozoe formula for a uniform heat flux, which fits all Prandtl numbers with one curve.", (100000.0, 0.7))
add("flat_plate_laminar_heat_flux_local_nusselt", G_PLATE, "Tells you how well heat moves at one spot of a flat plate in smooth flow when the wall gives the same heat flux everywhere. Use it for air, water and oils.", [("re", RE[1], "Must be finite and greater than 0. Good range: below 500 000."), ("pr", PR[1], "Must be finite and greater than 0. Good range: 0.6 or more.")], "The range flag `re` shows when `re` is 500 000 or more. The range flag `pr` shows when `pr` is below 0.6.", "the local Nusselt number", "Uses the laminar formula for a uniform wall heat flux, 0.453 times the square root of `re` times the cube root of `pr`.", (100000.0, 0.7))
add("flat_plate_turbulent_heat_flux_local_nusselt", G_PLATE, "Tells you how well heat moves at one spot of a flat plate in rough, whirling flow when the wall gives the same heat flux everywhere.", [("re", RE[1], "Must be finite and greater than 0. Good range: 500 000 to 100 000 000."), ("pr", PR[1], "Must be finite and greater than 0. Good range: 0.6 to 60.")], "The range flag `re` shows when `re` is outside 500 000 to 100 000 000. The range flag `pr` shows when `pr` is outside 0.6 to 60.", "the local Nusselt number", "Uses the turbulent formula for a uniform wall heat flux, 0.0308 times `re` to the power 4/5 times the cube root of `pr`.", (1000000.0, 0.7))
add("unheated_start_laminar_factor", G_PLATE, "Gives the number that you multiply a laminar local Nusselt number with when the first part of the plate is not heated.", [XI], "There is no range flag. The flag is always `None`.", "the correction factor, a multiplier. It is 1 when `xi_over_x` is 0", "Uses (1 - r to the power 3/4) to the power -1/3, with r equal to `xi_over_x`.", (0.25,))
add("unheated_start_turbulent_factor", G_PLATE, "Gives the number that you multiply a turbulent local Nusselt number with when the first part of the plate is not heated.", [XI], "There is no range flag. The flag is always `None`.", "the correction factor, a multiplier. It is 1 when `xi_over_x` is 0", "Uses (1 - r to the power 9/10) to the power -1/9, with r equal to `xi_over_x`.", (0.25,))
add("fand_cylinder_nusselt", G_CYL, "Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire or a pin in a stream.", [("re", RE_C[1], "Must be finite and greater than 0. Good range: 0.1 to 100 000."), ("pr", PR_T[1], PR_T[2])], "The range flag `re` shows when `re` is outside 0.1 to 100 000.", "the mean Nusselt number", "Uses the Fand formula, (0.35 + 0.34 square root of `re` + 0.15 `re` to the power 0.58) times `pr` to the power 0.3.", (10000.0, 7.0))
add("perkins_leppert_cylinder_nusselt", G_CYL, "Tells you how well heat moves between a round rod and a fluid that flows across it, with a change for the fluid that is warmer or colder at the wall.", [("re", RE_C[1], "Must be finite and greater than 0. Good range: 2000 to 120 000."), ("pr", PR_T[1], "Must be finite and greater than 0. Good range: 1 to 7."), ("viscosity_ratio", "Viscosity of the free stream divided by the viscosity at the wall.", "Must be finite and greater than 0.")], "The range flag `re` shows when `re` is outside 2000 to 120 000. The range flag `pr` shows when `pr` is outside 1 to 7.", "the mean Nusselt number", "Uses the Perkins and Leppert formula, (0.31 square root of `re` + 0.11 `re` to the power 0.67) times `pr` to the power 0.4 times the viscosity ratio to the power 0.25.", (10000.0, 7.0, 1.5))
add("sanitjai_goldstein_cylinder_nusselt", G_CYL, "Tells you how well heat moves between a round rod and a fluid that flows across it, for a wide range of fluids.", [("re", RE_C[1], "Must be finite and greater than 0. Good range: 2000 to 90 000."), ("pr", PR_T[1], "Must be finite and greater than 0. Good range: 0.7 to 176.")], "The range flag `re` shows when `re` is outside 2000 to 90 000. The range flag `pr` shows when `pr` is outside 0.7 to 176.", "the mean Nusselt number", "Uses the Sanitjai and Goldstein formula for a cylinder in cross flow.", (10000.0, 7.0))
for nm, wd, rng, meth, ex in (
    ("colebrook_friction_factor", "Colebrook", "4000 to 100 000 000 and `rel_roughness` outside 0 to 0.05", "Solves the Colebrook equation with Newton steps. It starts from the Haaland value.", (100000.0, 0.001)),
    ("haaland_friction_factor", "Haaland", "4000 to 100 000 000 and `rel_roughness` outside 0 to 0.05", "Uses the explicit Haaland formula.", (100000.0, 0.001)),
    ("swamee_jain_friction_factor", "Swamee and Jain", "5000 to 100 000 000 and `rel_roughness` outside 0.000001 to 0.05", "Uses the explicit Swamee and Jain formula.", (100000.0, 0.001)),
):
    lim = "Good range: 5000 to 100 000 000." if nm.startswith("swamee") else FR_RE[2].split("Must be finite and greater than 0. ")[1]
    rr = "Must be finite and 0 or more. Good range: 0.000001 to 0.05." if nm.startswith("swamee") else FR_RR[2]
    add(nm, G_TURB, f"Tells you how much pressure a rough tube loses to wall friction in turbulent flow. It gives the Darcy friction factor by the {wd} method.", [("re", FR_RE[1], "Must be finite and greater than 0. " + lim), (FR_RR[0], FR_RR[1], rr)], f"The range flag `re` shows when `re` is outside {rng.split(' and ')[0]}. The range flag `rel_roughness` shows when `rel_roughness` is outside its good range.", "the Darcy friction factor (not the Fanning factor)", meth, ex)
for nm, wd, meth in (("lyon_nusselt", "the same heat flux along the wall", "Uses the Lyon formula, 7.0 + 0.025 `pe` to the power 0.8."), ("seban_shimazaki_nusselt", "the same wall temperature", "Uses the Seban and Shimazaki formula, 5.0 + 0.025 `pe` to the power 0.8."), ("skupinski_nusselt", "the same heat flux along the wall", "Uses the Skupinski formula, 4.82 + 0.0185 `pe` to the power 0.827.")):
    add(nm, G_TURB, f"Tells you how well heat moves from the wall of a tube to a liquid metal in turbulent flow, with {wd}.", [PE], "The range flag `pe` shows when `pe` is outside 100 to 10 000.", "the Nusselt number based on the inner tube diameter", meth, (1000.0,))
add("vdi_laminar_mean_nusselt_t", G_LAM, "Tells you how well heat moves in a short tube, in smooth flow at constant wall temperature, where the flow still develops. It gives the mean over the tube length.", [RE_T, ("pr", PR_T[1], "Must be finite and greater than 0. Good range: 0.1 to 1000."), DL], "The range flag `re` shows when `re` is above 2300. The range flag `pr` shows when `pr` is outside 0.1 to 1000.", "the mean Nusselt number. It is 3.66 when `d_over_l` is 0", "Uses the VDI formula that joins the developed value 3.66 with the entry value.", (1000.0, 7.0, 0.05))
add("shah_entry_mean_nusselt_t", G_LAM, "Tells you how well heat moves in a short tube, in smooth flow at constant wall temperature, where the flow has a developed velocity profile. It gives the mean over the tube length.", [RE_T, PR_T, DL], "The range flag `re` shows when `re` is above 2300.", "the mean Nusselt number. It is 3.657 when `d_over_l` is 0", "Uses the Shah pieces of the Graetz number, with a small jump between the pieces.", (1000.0, 7.0, 0.05))
for nm, kind, meth in (("shah_london_rectangular_nusselt_t", "at constant wall temperature", "Uses the Shah and London polynomial for constant wall temperature."), ("shah_london_rectangular_nusselt_h1", "with constant heat flux along the tube and constant temperature around it", "Uses the Shah and London polynomial for the H1 case.")):
    add(nm, G_LAM, f"Tells you how well heat moves in a rectangular duct in smooth, fully developed flow, {kind}.", [ASP], "There is no range flag. The flag is always `None`.", "the Nusselt number based on the hydraulic diameter of the duct", meth, (0.5,))
add("rectangular_hydraulic_diameter", G_LAM, "Gives the length that stands for the width of a rectangular duct. Use it for `re` and for the Nusselt number of such a duct.", [("width", "Width of the duct.", "Must be finite and greater than 0."), ("height", "Height of the duct.", "Must be finite and greater than 0.")], "There is no range flag. The flag is always `None`.", "the hydraulic diameter, in the unit of the inputs", "Uses 2 times width times height, divided by width plus height.", (2.0, 3.0), unit="length")

def stub_sig(name):
    t = open("python/pyrmathhtconv/__init__.pyi").read()
    m = re.search(rf"def {name}\(([^)]*)\) -> Estimate", t)
    return f"{name}({m.group(1)}) -> Estimate"

out = {}
for f in F:
    n = f["name"]
    sig = stub_sig(n)
    unit_in = "every input has no unit." if f["unit"] == "none" else "every input is a length in the same unit (for example metres)."
    rows = "\n".join(f"  | `{a}` | `float` | {'none' if f['unit']=='none' else 'length'} | {m} | {l} |" for a, m, l in f["params"])
    args = ", ".join(repr(x) for x in f["example"])
    res = getattr(ht, n)(*f["example"])
    names = ", ".join(f"`{a}`" for a, _, _ in f["params"])
    resunit = "It has no unit." if f["unit"] == "none" else "It has the unit of the inputs."
    errs = ", ".join(f"`{a}`" for a, *_ in f["params"])
    sec = f"""### `{n}`

- **In plain words:** {f['words']}

- **Call:** `{sig}`. The `{n}_f32` function has the same arguments and calculates in binary32.

- **Inputs:** {unit_in}

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
{rows}

- **Result:** An `Estimate` with {f['result']}. {f['flag']} {resunit}

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.{n}({args})
print(result)
```

Output:

```text
{res}
```

- **Method:** {f['method']}
"""
    out[n] = (f, sec)

text = open("python/README.md").read()
for g in {f["group"] for f, _ in out.values()}:
    secs = "\n".join(s for f, s in out.values() if f["group"] == g)
    rows = "".join(f"| [`{n}`](#{n}) | {g} |\n" for n, (f, _) in out.items() if f["group"] == g)
    # table rows: after the last row of the group
    lines = text.split("\n")
    last = max(i for i, l in enumerate(lines) if l.endswith(f"| {g} |") and l.startswith("| [`"))
    lines[last + 1:last + 1] = rows.rstrip("\n").split("\n")
    text = "\n".join(lines)
    # sections: before the next "#### " heading after the group's heading
    head = text.index(f"#### {g}\n")
    nxt = [m.start() for m in re.finditer(r"^#### ", text, re.M) if m.start() > head]
    nxt = nxt[0] if nxt else text.index("The Rust library has more functions")
    text = text[:nxt] + secs + "\n" + text[nxt:]
text = text.replace("The package has the 31 functions above.", "The package has the 50 functions above.")
m = re.search(r"^Not in this language: (.*)$", text, re.M)
items = [x for x in m.group(1).split(", ") if x not in out]
text = text.replace(m.group(0), "Not in this language: " + ", ".join(items))
open("python/README.md", "w").write(text)
