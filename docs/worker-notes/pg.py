import re
p = "docs/pages/functions.md"
s = open(p).read()
m = {"Convection": "Convection", "Nusselt number": "Nusselt_number",
     "Reynolds number": "Reynolds_number", "Prandtl number": "Prandtl_number",
     "Natural convection": "Natural_convection", "Fin efficiency": "Fin_(extended_surface)"}
a = s.index("**Main topics:**")
b = s.index("**A worked example")
sec = s[a:b]
n = 0


def f(mo):
    global n
    t = mo.group(2)
    if t in m:
        n += 1
        return mo.group(1) + "[" + t + "](https://en.wikipedia.org/wiki/" + m[t] + ")</abbr>"
    return mo.group(0)


sec2 = re.sub(r'(<abbr title="[^"]*">)([^<]+)</abbr>', f, sec)
open(p, "w").write(s[:a] + sec2 + s[b:])
print(n)
