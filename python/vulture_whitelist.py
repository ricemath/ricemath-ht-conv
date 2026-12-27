#!/usr/bin/env python3
# vulture whitelist: public stub parameters and public enum members / attributes (owner 2026-12-02)
"""Copyright (c) 2026 Kevin J. Rice. Public stub parameter references."""

__all__ = [
    "ALIGNED",
    "FROM_FLUID",
    "STAGGERED",
    "TO_FLUID",
    "d_over_l",
    "fd",
    "heat_flow",
    "position",
    "pr",
    "re",
    "viscosity_ratio",
]
re = pr = fd = heat_flow = viscosity_ratio = d_over_l = 0
position = TO_FLUID = FROM_FLUID = ALIGNED = STAGGERED = 0
