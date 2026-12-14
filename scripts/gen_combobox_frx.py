#!/usr/bin/env python3
"""Generate tests/visual/forms/comboboxes.frx.

Writes the VB6 form-resource companion for the comboboxes visual corpus.
Each combo that carries design-time items gets one ListItems record:

    [u16 item_count][u16 type word 0x0007]
    for each item: [u16 byte_size][chars as single bytes, ISO-8859-1]

(ItemData records use a 0x0003 type word; the fixture-verified string-list
record — Form_Settings_Record.frx in test-data — uses 0x0007.)

The .frm references these records as `List = "comboboxes.frx":OFFSET`
(hex offsets). This script prints the offsets in order; keep the .frm
in sync (regenerate the .frx from this script when items change).
"""

import struct
import sys

OUT = "tests/visual/forms/comboboxes.frx"

greek = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta",
         "Theta", "Iota", "Kappa", "Lambda", "Mu", "Nu", "Xi", "Omicron"]

entries = [
    ("many_list", greek),
    ("many_simple", greek),
    ("disabled", ["Disabled one", "Disabled two"]),
    ("colors", ["Red on yellow", "Second red item"]),
    ("big_font", ["Courier New large", "Second large item"]),
    ("unicode", ["Ångström", "café naïve", "Über", "Straße"]),
    ("flat", ["Flat appearance", "Second flat item"]),
    ("rtl", ["RTL first item", "Second RTL item"]),
    ("hidden", ["Hidden combo", "Second hidden item"]),
]

blob = bytearray(struct.pack("<I", 8) + b"lt\0\0" + struct.pack("<I", 0))
# VB6 always starts a .frx with one 12-byte Empty record; its reader scans
# from there.
offsets = []
for _name, items in entries:
    offsets.append(len(blob))
    blob += struct.pack("<H", len(items))
    blob += struct.pack("<H", 0x0007)
    for item in items:
        chars = item.encode("cp1252")
        blob += struct.pack("<H", len(chars)) + chars

with open(OUT, "wb") as handle:
    handle.write(bytes(blob))

for (name, _), offset in zip(entries, offsets):
    print(f"{name}: List = \"comboboxes.frx\":{offset:04X}")
print(f"# {len(blob)} bytes -> {OUT}", file=sys.stderr)
