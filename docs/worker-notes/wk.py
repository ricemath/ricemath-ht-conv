import re, glob
W = "https://en.wikipedia.org/wiki/"
rules = [
    ("friction_factor", "Darcy_friction_factor_formulae", "Darcy friction factor formulae"),
    ("dittus_boelter", "Dittus–Boelter_equation", "Dittus–Boelter equation"),
    ("churchill_bernstein", "Churchill–Bernstein_equation", "Churchill–Bernstein equation"),
    ("richardson", "Richardson_number", "Richardson number"),
    ("hydraulic_diameter", "Hydraulic_diameter", "hydraulic diameter"),
    ("fin", "Fin_(extended_surface)", "fin (extended surface)"),
    ("enclosure", "Natural_convection", "natural convection"),
    ("conductivity_ratio", "Natural_convection", "natural convection"),
    ("natural", "Natural_convection", "natural convection"),
    ("vertical_plate", "Natural_convection", "natural convection"),
    ("horizontal_cylinder", "Natural_convection", "natural convection"),
    ("horizontal_plate", "Natural_convection", "natural convection"),
    ("vertical_cylinder", "Natural_convection", "natural convection"),
    ("flat_plate", "Boundary_layer", "boundary layer"),
    ("unheated_start", "Boundary_layer", "boundary layer"),
    ("tube_bank", "Heat_exchanger", "heat exchanger"),
    ("mixed_convection", "Convection", "convection"),
    ("batch", "Convection", "convection"),
    ("in_range", "Convection", "convection"),
    ("checked", "Convection", "convection"),
]


def pick(n):
    for k, u, t in rules:
        if k in n:
            return u, t
    return "Nusselt_number", "Nusselt number"


for f in glob.glob("src/*.rs"):
    src = open(f).read()
    L = src.split("\n")
    out = []
    i = 0
    ch = False
    while i < len(L):
        if L[i] == "/// # See also":
            j = i + 1
            while j < len(L) and L[j].startswith("///"):
                j += 1
            block = L[i:j]
            k = j
            while k < len(L) and L[k].lstrip().startswith("#["):
                k += 1
            m = re.match(r"\s*pub fn (\w+)", L[k]) if k < len(L) else None
            out.extend(block)
            if m and not any("wikipedia" in x for x in block):
                u, t = pick(m.group(1))
                out.append(f"/// - Reading aid, not a source: [{t}]({W}{u}) on English Wikipedia.")
                ch = True
            i = j
            continue
        out.append(L[i])
        i += 1
    if ch:
        open(f, "w").write("\n".join(out))
