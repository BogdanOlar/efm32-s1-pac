#!/usr/bin/env python3
"""Checks chiptool's output, which `update.sh` leaves in `target/ir_<chip>.yaml`.

1. Nothing of an SVD file may get lost or change: peripherals, interrupts, registers, fields, and the names and values of the
   enums. The transforms can only change names and group things. chiptool doesn't report mistakes like a `Delete` which
   matches too much, or a merge of enums which aren't the same. Exits with an error if there is a problem.

2. Writes `svd/differences.txt`: what one chip has, but another chip doesn't have, or has in another form (see `COMPARED`).
   This file is committed, so that new differences are visible in `git diff`.
"""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

try:
    import yaml
except ImportError:
    sys.exit("PyYAML not found. Install the package `python3-pyyaml` or `python3-yaml`, or use `pip install pyyaml`")

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = "efm32pg1b"
CHIPS = [REFERENCE, "efm32jg1b", "efm32pg12b", "efm32jg12b", "efm32gg11", "efm32gg12b"]

# The chips to compare for `svd/differences.txt`. If the second one is also compared with the reference, then the comparison
# with another chip only has what the reference doesn't have
COMPARED = [
    (REFERENCE, "efm32jg1b"),
    (REFERENCE, "efm32pg12b"),
    ("efm32pg12b", "efm32jg12b"),
    (REFERENCE, "efm32gg11"),
    ("efm32pg12b", "efm32gg11"),
    ("efm32gg11", "efm32gg12b"),
]

# Fields which are different from the SVD file on purpose: (pattern for the chips, register, SVD bits, bits in the PAC), with
# the bits as (offset, size)
INTENDED = [
    # The TIMERs are 16 bits wide, the SVD files have the 32 bits of the WTIMERs (reference manuals, 19.1 for the EFM32PG12
    # and EFM32JG12, and 22.1 for the EFM32GG11 and EFM32GG12B)
    (r"efm32([pj]g12b|gg11|gg12b)", r"TIMER\d\.(CNT|TOPB?|CC\d_CCV[PB]?)", (0, 32), (0, 16)),
]

# Registers with the type of a larger one on purpose: (pattern for the chips, register). Their fields have to start at the
# same bits, but can be wider, and the type can have more of them
WIDER = [
    # Endpoint 0 is in one array with the others. Its fields for the packet size and the number of packets are narrower. The
    # values of its MPS field are in `usb::vals::Ep0Mps`
    ("efm32gg1(1|2b)", r"USB\.D[IO]EP0(CTL|TSIZ)"),
    # All of the start addresses are in the same FIFO RAM, but these two fields have 11 bits instead of 12
    ("efm32gg1(1|2b)", r"USB\.DIEPTXF[12]"),
    # Always compares the whole address, the others have a byte mask
    ("efm32gg11", r"ETH\.SPECADDR1TOP"),
]

# Fields without the enum of the SVD file on purpose: (pattern for the chips, field)
WITHOUT_ENUM = [
    # Has a bit for each message object, but the enum has the values of one bit
    ("efm32gg1(1|2b)", r"CAN\d\.TRANSREQ\.TXRQSTOUT"),
]

# Fields with the enum of a larger one on purpose: (pattern for the chips, field). It has to have all of their values, with
# the same names, but can have more of them
MORE_VARIANTS = [
    # A location is only a number in a table of the datasheet, and each channel has another number of them
    (r"efm32.+", r"PRS\.ROUTELOC\d\.CH\d+LOC"),
    # The same for the fourth channel of the timers, which has one location less than the others
    ("efm32gg12b", r"W?TIMER\d\.ROUTELOC0\.CC3LOC"),
]

# Names which are different from the SVD file on purpose: (pattern for the chips, "interrupt" or the field of the enum,
# {SVD name: PAC name})
RENAMED = [
    # Has only one, without a number. The other chips have a CRYPTO0, and some of them also a CRYPTO1
    (r"efm32[pj]g1b", r"interrupt|LDMA\.CH\d_REQSEL\.SOURCESEL", {"CRYPTO": "CRYPTO0"}),
    # PRSH is another group of channels on each chip
    (r"efm32[pj]g12?b", r"PRS\.CH\d+_CTRL\.SOURCESEL", {"PRSL": "PRSCH0TO7", "PRSH": "PRSCH8TO15"}),
    ("efm32gg12b", r"PRS\.CH\d+_CTRL\.SOURCESEL", {"PRSL": "PRSCH0TO7", "PRS": "PRSCH8TO15"}),
    ("efm32gg11", r"PRS\.CH\d+_CTRL\.SOURCESEL", {"PRSL": "PRSCH0TO7", "PRS": "PRSCH8TO15", "PRSH": "PRSCH16TO23"}),
    # The comparator which the register is for: they have the same type
    (r"efm32.+", r"US?ART\d\.TIMECMP\d\.TSTOP", {"TCMP0": "TCMP", "TCMP1": "TCMP", "TCMP2": "TCMP"}),
]

ACCESS = {"read-only": "Read", "write-only": "Write", "read-write": "ReadWrite"}


class Loader(getattr(yaml, "CSafeLoader", yaml.SafeLoader)):
    """Only recognizes integers: names like `On`, `Off` and `Null` must stay strings."""

    yaml_implicit_resolvers = {
        first: [resolver for resolver in resolvers if resolver[0] == "tag:yaml.org,2002:int"]
        for first, resolvers in yaml.SafeLoader.yaml_implicit_resolvers.items()
    }


class Ir:
    """chiptool's intermediate representation, as a dictionary for each kind of item."""

    def __init__(self, chip):
        path = ROOT / "target" / f"ir_{chip}.yaml"
        with open(path) as file:
            ir = yaml.load(file, Loader=Loader)
        self.device = ir["device/"]
        self.blocks, self.fieldsets, self.enums = (
            {key.split("/", 1)[1]: value for key, value in ir.items() if key.startswith(kind)}
            for kind in ("block/", "fieldset/", "enum/")
        )


def offsets(item, start):
    """The offsets of all of the elements of an item, which can be an array."""
    array = item.get("array")
    if not array:
        return [start]
    if "offsets" in array:
        return [start + offset for offset in array["offsets"]]
    return [start + i * array["stride"] for i in range(array["len"])]


def registers(ir, block, base):
    """All of the registers of a block and of the blocks inside of it: (address, register)."""
    for item in ir.blocks[block]["items"]:
        for address in offsets(item, base + item["byte_offset"]):
            if "block" in item:
                yield from registers(ir, item["block"], address)
            else:
                yield address, item


def normalized(name):
    """Names without the differences which come from changing their case."""
    return name.replace("_", "").lower()


def listed(exceptions, chip, name):
    return any(re.fullmatch(chips, chip) and re.fullmatch(pattern, name) for chips, pattern in exceptions)


def renamed(chip, where, name):
    """The name which something of the SVD file has in the PAC."""
    for chips, pattern, new_names in RENAMED:
        if re.fullmatch(chips, chip) and re.fullmatch(pattern, where):
            name = new_names.get(name, name)
    return name


def check_svd(chip, ir):
    svd = ET.parse(ROOT / "svd" / f"{chip}.svd").getroot()
    problems = []

    for tag in ("dim", "cluster"):
        if next(svd.iter(tag), None) is not None:
            problems.append(f"<{tag}> isn't supported by this script")
    if any("derivedFrom" in element.attrib for element in svd.iter()):
        problems.append("derivedFrom isn't supported by this script")

    interrupts = {(i["name"], i["value"]) for i in ir.device["interrupts"]}
    svd_interrupts = {
        (renamed(chip, "interrupt", i.findtext("name")), int(i.findtext("value"), 0)) for i in svd.iter("interrupt")
    }
    problems += [f"interrupt {name} = {value}: only on one side" for name, value in interrupts ^ svd_interrupts]
    handlers = set(re.findall(r"PROVIDE\((\w+) = ", (ROOT / f"device-{chip}.x").read_text()))
    problems += [f"interrupt {name}: device-{chip}.x isn't up to date" for name in handlers ^ {i[0] for i in interrupts}]

    peripherals = {p["base_address"]: p for p in ir.device["peripherals"]}
    count = {"peripherals": 0, "registers": 0, "fields": 0, "enum values": 0}

    for svd_peripheral in svd.iter("peripheral"):
        count["peripherals"] += 1
        base = int(svd_peripheral.findtext("baseAddress"), 0)
        peripheral = peripherals.get(base)
        if not peripheral or not peripheral.get("block"):
            problems.append(f"{svd_peripheral.findtext('name')}: lost")
            continue
        found = dict(registers(ir, peripheral["block"], base))

        for svd_register in svd_peripheral.iter("register"):
            count["registers"] += 1
            name = f"{svd_peripheral.findtext('name')}.{svd_register.findtext('name')}"
            register = found.pop(base + int(svd_register.findtext("addressOffset"), 0), None)
            if register is None:
                problems.append(f"{name}: lost")
                continue
            access = ACCESS.get(svd_register.findtext("access"))
            if access and access != register.get("access", "ReadWrite"):
                problems.append(f"{name}: access is {register.get('access')} instead of {access}")

            fields = {}
            for field in ir.fieldsets.get(register.get("fieldset"), {}).get("fields", []):
                for offset in offsets(field, field["bit_offset"]):
                    fields[(offset, field["bit_size"])] = field

            for svd_field in svd_register.iter("field"):
                count["fields"] += 1
                bits = (int(svd_field.findtext("bitOffset"), 0), int(svd_field.findtext("bitWidth"), 0))
                field_name = f"{name}.{svd_field.findtext('name')}"
                for chips, pattern, svd_bits, pac_bits in INTENDED:
                    if re.fullmatch(chips, chip) and bits == svd_bits and re.fullmatch(pattern, name):
                        bits = pac_bits
                values = {
                    int(value.findtext("value"), 0): normalized(renamed(chip, field_name, value.findtext("name")))
                    for value in svd_field.iter("enumeratedValue")
                    if value.findtext("value")
                }
                count["enum values"] += len(values)
                if listed(WITHOUT_ENUM, chip, field_name):
                    values = {}

                if "fieldset" not in register and bits == (0, 32):  # Plain `u32` register
                    if values:
                        problems.append(f"{field_name}: lost its enum")
                    continue
                if listed(WIDER, chip, name) and bits not in fields:
                    bits = next((b for b in fields if b[0] == bits[0] and b[1] > bits[1]), bits)
                    values = {}
                field = fields.pop(bits, None)
                if field is None:
                    problems.append(f"{field_name}: lost, or at other bits")
                    continue

                if values and "enum" not in field:
                    problems.append(f"{field_name}: lost its enum")
                elif values:
                    variants = {v["value"]: normalized(v["name"]) for v in ir.enums[field["enum"]]["variants"]}
                    if listed(MORE_VARIANTS, chip, field_name):
                        variants = {value: name for value, name in variants.items() if value in values}
                    if values != variants:
                        problems.append(f"{field_name}: {field['enum']} has other names or values")
            if not listed(WIDER, chip, name):
                problems += [f"{name}.{field['name']}: not in the SVD file" for field in fields.values()]
        problems += [f"{svd_peripheral.findtext('name')}.{r['name']}: not in the SVD file" for r in found.values()]

    print(f"{chip}: {', '.join(f'{n} {what}' for what, n in count.items())}: {len(problems)} problems")
    for problem in problems[:50]:
        print(f"    {problem}")
    return not problems


def rust_type(size):
    return "bool" if size == 1 else "u8" if size <= 8 else "u16" if size <= 16 else "u32"


def shortened(names):
    """`Loc8, Loc9, Loc10` -> `Loc8..Loc10`"""
    result = []
    for name in sorted(names, key=lambda name: [int(s) if s.isdigit() else s for s in re.split(r"(\d+)", name)]):
        match = re.fullmatch(r"(.*?)(\d+)", name)
        last = result[-1] if result else None
        if match and last and last[0] == match[1] and last[2] + 1 == int(match[2]):
            last[2] += 1
        else:
            result.append([match[1], int(match[2]), int(match[2])] if match else [name, None, None])
    return ", ".join(
        prefix if first is None else f"{prefix}{first}" if first == last else f"{prefix}{first}..{prefix}{last}"
        for prefix, first, last in result
    )


def modules(ir):
    return {block.split("::")[0] for block in ir.blocks}


def differences(a, b):
    """What `a` has, but `b` doesn't have, or has in another form."""
    compile_errors, silent = [], []

    def by_name(items):
        return {item["name"]: item for item in items}

    def compare(old, new, what):
        """Compares two dictionaries of descriptions, and returns the names which are in both."""
        for name in old:
            if name not in new:
                compile_errors.append(f"{what(name)}: missing")
        return [name for name in old if name in new]

    old, new = by_name(a.device["peripherals"]), by_name(b.device["peripherals"])
    for name in compare(old, new, lambda name: name):
        if old[name].get("block") != new[name].get("block"):
            compile_errors.append(f"{name}: {old[name].get('block')} -> {new[name].get('block')}")
    compare(by_name(a.device["interrupts"]), by_name(b.device["interrupts"]), lambda name: f"Interrupt::{name}")

    # If the other chip doesn't have any instance of a peripheral, then it's one line, and not one for each type
    gone = modules(a) - modules(b)
    compile_errors += [f"{module}::*: missing" for module in gone]
    a_blocks, a_fieldsets, a_enums = (
        {name: value for name, value in items.items() if name.split("::")[0] not in gone}
        for items in (a.blocks, a.fieldsets, a.enums)
    )

    for block in compare(a_blocks, b.blocks, str):
        old, new = by_name(a.blocks[block]["items"]), by_name(b.blocks[block]["items"])
        for name in compare(old, new, lambda name: f"{block}.{name}()"):
            for key in ("fieldset", "block", "access"):
                if old[name].get(key) != new[name].get(key):
                    compile_errors.append(f"{block}.{name}(): {key} {old[name].get(key)} -> {new[name].get(key)}")
            if ("array" in old[name]) != ("array" in new[name]):
                compile_errors.append(f"{block}.{name}(): only one of them is an array")
            elif len(offsets(old[name], 0)) > len(offsets(new[name], 0)):
                silent.append(f"{block}.{name}(n): {len(offsets(old[name], 0))} -> {len(offsets(new[name], 0))} elements")

    for fieldset in compare(a_fieldsets, b.fieldsets, str):
        old, new = (by_name(ir.fieldsets[fieldset].get("fields", [])) for ir in (a, b))
        for name in compare(old, new, lambda name: f"{fieldset}.{name}()"):
            old_type, new_type = (f[name].get("enum") or rust_type(f[name]["bit_size"]) for f in (old, new))
            if old_type != new_type:
                compile_errors.append(f"{fieldset}.{name}(): {old_type} -> {new_type}")
            if ("array" in old[name]) != ("array" in new[name]):
                compile_errors.append(f"{fieldset}.{name}(): only one of them is an array")
            elif len(offsets(old[name], 0)) > len(offsets(new[name], 0)):
                silent.append(f"{fieldset}.{name}(n): {len(offsets(old[name], 0))} -> {len(offsets(new[name], 0))} elements")
            if old[name]["bit_offset"] != new[name]["bit_offset"]:
                silent.append(f"{fieldset}.{name}(): bit {old[name]['bit_offset']} -> {new[name]['bit_offset']}")

    for enum in compare(a_enums, b.enums, str):
        old, new = ({v["name"]: v["value"] for v in ir.enums[enum]["variants"]} for ir in (a, b))
        missing, extra = [n for n in old if n not in new], [n for n in new if n not in old]
        if missing:
            compile_errors.append(f"{enum}: missing {shortened(missing)}")
        if extra:
            compile_errors.append(f"{enum}: also has {shortened(extra)}")
        changed = [f"{n} {old[n]} -> {new[n]}" for n in old if n in new and old[n] != new[n]]
        if changed:
            silent.append(f"{enum}: {', '.join(changed)}")

    return compile_errors, silent


def names(ir):
    """The names of everything in a PAC, in the way `differences()` writes them."""
    result = {peripheral["name"] for peripheral in ir.device["peripherals"]}
    result |= {f"Interrupt::{interrupt['name']}" for interrupt in ir.device["interrupts"]}
    result |= {*ir.blocks, *ir.fieldsets, *ir.enums, *(f"{module}::*" for module in modules(ir))}
    for name, block in ir.blocks.items():
        result |= {f"{name}.{item['name']}({n})" for item in block["items"] for n in ("", "n")}
    for name, fieldset in ir.fieldsets.items():
        result |= {f"{name}.{field['name']}({n})" for field in fieldset.get("fields", []) for n in ("", "n")}
    return result


def main():
    irs = {chip: Ir(chip) for chip in CHIPS}
    # Not `all()` of a generator, to see the problems of all of the chips
    ok = all([check_svd(chip, ir) for chip, ir in irs.items()])

    lines = [
        "Generated by svd/check.py, don't edit.",
        "What the first chip has, but the second one doesn't have, or has in another form. Things which only the second one",
        "has aren't listed, except for enum variants, since a `match` has to handle them.",
    ]
    for first, second in COMPARED:
        compile_errors, silent = differences(irs[first], irs[second])
        title = f"{first} -> {second}"
        if first != REFERENCE and (REFERENCE, second) in COMPARED:
            known = names(irs[REFERENCE])
            compile_errors, silent = (
                [line for line in part if line.split(": ")[0] not in known] for part in (compile_errors, silent)
            )
            title += f", what {REFERENCE} doesn't have"
        for what, found in (
            ("doesn't compile", compile_errors),
            ("compiles, but the positions, values or sizes are different", silent),
        ):
            lines += ["", f"# {title}: {what}", "", *(sorted(found) or ["Nothing"])]
        print(f"{title}: {len(compile_errors) + len(silent)} differences, see svd/differences.txt")
    (ROOT / "svd" / "differences.txt").write_text("\n".join(lines) + "\n")

    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
