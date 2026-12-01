#!/usr/bin/env python3
"""Generate rectangular duct reference rows from the stated formulas."""
import argparse
import datetime
import platform
from pathlib import Path
import mpmath as mp
import numpy as np
import ht

ROOT = Path(__file__).resolve().parents[2]
ASPECTS = [0.0, 2.0**-20, 0.05, 0.1, 0.125, 0.25, 0.5, 0.75, 1.0]
PAIRS = [(1, 1), (1, 2), (2, 1), (2, 4), (0.1, 10), (3, 7), (0.001, 2000), (9, 9)]

def t_value(a):
    return mp.mpf('7.541') * (1-mp.mpf('2.610')*a+mp.mpf('4.970')*a**2-mp.mpf('5.119')*a**3+mp.mpf('2.702')*a**4-mp.mpf('0.548')*a**5)

def h_value(a):
    return mp.mpf('8.235') * (1-mp.mpf('2.0421')*a+mp.mpf('3.0853')*a**2-mp.mpf('2.4765')*a**3+mp.mpf('1.0578')*a**4-mp.mpf('0.1861')*a**5)

def generate(date, suffix=''):
    mp.mp.dps = 70
    path = ROOT / 'tests/data' / f'rectangular_duct{suffix}.tsv'
    rows = []
    for name, formula in (('shah_london_rectangular_nusselt_t', t_value), ('shah_london_rectangular_nusselt_h1', h_value)):
        for a in ASPECTS:
            oracle = formula(mp.mpf(str(a)))
            route_x = float(ht.conv_internal.Nu_laminar_rectangular_Shan_London(a)) if name.endswith('h1') else float(np.float64(formula(np.float64(a))))
            rows.append(f'{name}\t{a}\t-\t{float(oracle):.17g}\t{mp.nstr(oracle, 40)}\t{route_x:.17g}\t{32 if not suffix else 8}\t-\t-')
        for bad in ('-0.1', '1.1', 'nan'):
            rows.append(f'{name}\t{bad}\t-\t-\t-\t-\t-\tInvalidInput\t-')
    for w, h in PAIRS:
        v = 2 * mp.mpf(str(w)) * mp.mpf(str(h)) / (mp.mpf(str(w)) + mp.mpf(str(h)))
        rows.append(f'rectangular_hydraulic_diameter\t{w}\t{h}\t{float(v):.17g}\t{mp.nstr(v, 40)}\t-\t8\t-\t-')
    header = f'# generator=gen_rectangular_duct.py python={platform.python_version()} mpmath={mp.__version__} numpy={np.__version__} ht={ht.__version__} date={date} precision=70 bound=|y-o|<=k*eps*scale\n'
    path.write_text(header + 'function\ta1\ta2\to\to_dec\tx\tk\terror\trange\n' + '\n'.join(rows) + '\n', encoding='utf-8')

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--date', default=datetime.date.today().isoformat())
    args = parser.parse_args()
    generate(args.date)
    generate(args.date, '_f32')
