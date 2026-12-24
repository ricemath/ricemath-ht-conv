base = ["churchill_ozoe_flat_plate_local_nusselt", "churchill_ozoe_heat_flux_local_nusselt",
        "flat_plate_laminar_average_nusselt", "flat_plate_laminar_heat_flux_local_nusselt",
        "flat_plate_laminar_local_nusselt", "flat_plate_mixed_average_nusselt",
        "flat_plate_turbulent_heat_flux_local_nusselt", "flat_plate_turbulent_local_nusselt",
        "unheated_start_laminar_factor", "unheated_start_turbulent_factor"]
camel = lambda s: "".join(p.capitalize() for p in s.split("_"))
lines = ""
for b in base:
    c = camel(b)
    lines += '\t\t"%s_u": %sU[float64],\n\t\t"%s_propagate": %sPropagate[float64],\n' % (b, c, b, c)
s = open("go/tube_bank_test.go").read()
key = "func tubeBankPublicPorts() map[string]any {\n\treturn map[string]any{\n"
assert key in s
open("go/tube_bank_test.go", "w").write(s.replace(key, key + lines, 1))
