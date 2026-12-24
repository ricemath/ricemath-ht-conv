import contextlib
import io
import sys

p = "python/README.md"
s = open(p).read()
start = s.index("```python\nimport pyrmathhtconv as ht\n\n# Plain call")
end = s.index("```\n", start + 10) + 4
body = '''import pyrmathhtconv as ht


class Measured:
    """A measured number: a nominal value and one standard deviation."""

    def __init__(self, nominal, std_dev, slope=1.0):
        self.nominal, self.std_dev, self.slope = nominal, std_dev, slope

    def __sub__(self, other):
        return Measured(self.nominal - float(other), self.std_dev, self.slope)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, self.std_dev, factor * self.slope)

    def __radd__(self, base):
        return Measured(base + self.nominal, self.std_dev, self.slope)


# re_m is a measured Reynolds number, an object with nominal and std_dev.
re_m = Measured(2.0e4, 200.0)

# Plain call: a number in, an estimate out.
plain = ht.colburn_nusselt(2.0e4, 0.7)
print(f"plain value = {plain.value:.4f}")

# Uncertain call: the same function name and the same argument order.
uncertain = ht.colburn_nusselt(re_m, 0.7)
print(f"uncertain value = {uncertain.value.nominal:.4f}")
print(f"std_dev = {abs(uncertain.value.slope) * uncertain.value.std_dev:.4f}")
'''
sys.path.insert(0, "python")
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    exec(compile(body, "x", "exec"), {"__name__": "__main__"})
out = buf.getvalue()
print(out)
new = "```python\n" + body + "```\n\nOutput:\n\n```text\n" + out + "```\n"
s = s[:start] + new + s[end:]
open(p, "w").write(s)
