"""Generate focused mixed convection values independently of the Rust implementation."""
from __future__ import annotations
import argparse
import datetime
import math
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = "function\tvariant\ta1\ta2\ta3\terror\to\tbound\trange\n"

def rows(cast):
    out = []
    for forced in (0, 1, 10, 100):
        for ratio in (0, 1e-8, .1, .5, .9, 1 - 2**-20, 2):
            for n in (3, 3.5, 4, 1):
                for assisting in (True, False):
                    natural = cast(forced * ratio)
                    forced_t = cast(forced)
                    n_t = cast(n)
                    variant = "assisting" if assisting else "opposing"
                    if forced_t == 0:
                        if natural == 0:
                            out.append(f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}\t{n_t}\tno_value\t-\t-\t-\n")
                            continue
                        val = natural
                    else:
                        x = (natural / forced_t) ** n_t
                        z = 1 + x if assisting else 1 - x
                        if z <= 0:
                            out.append(f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}\t{n_t}\tno_value\t-\t-\t-\n")
                            continue
                        val = forced_t * (z ** (1/n_t))
                    out.append(f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}\t{n_t}\t-\t{val:.17g}\t{max(abs(val)*2e-6,1e-12) if cast is float else max(abs(val)*2e-5,1e-7):.17g}\t{'exponent' if n_t < 3 or n_t > 4 else '-'}\n")
    for gr,re in ((0,1),(1,1),(.1,1),(10,1),(100,1),(1,10),(100,10),(1000,10),(1,100),(1000,100),(1e4,100),(1e6,100)):
        val=gr/(re*re)
        out.append(f"richardson_number\t-\t{cast(gr)}\t{cast(re)}\t-\t-\t{cast(val):.17g}\t{max(abs(val)*2e-6,1e-12) if cast is float else max(abs(val)*2e-5,1e-7):.17g}\t{'ri' if val < .1 or val > 10 else '-'}\n")
    return out

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--date',default=str(datetime.date.today()))
    args=parser.parse_args()
    for name,cast in (("mixed_convection.tsv",float),("mixed_convection_f32.tsv",lambda x: __import__('struct').unpack('f',__import__('struct').pack('f',x))[0])):
        (ROOT/'tests/data'/name).write_text(f"# generator=gen_mixed_convection.py date={args.date} precision=python-float\n"+HEADER+''.join(rows(cast)),encoding='utf-8')
if __name__ == '__main__': main()
