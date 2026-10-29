"""Print the source-derived facts retained in 05-schematic-nets.txt."""
import sys
import xml.etree.ElementTree as ET

if len(sys.argv) != 5:
    raise SystemExit("usage: extract-nets.py FRONT.sch BACK.sch PULSES.sch VOLTS.sch")

for name, path in zip(("Front", "Back", "Pulses", "Volts"), sys.argv[1:]):
    root = ET.parse(path)
    print("\n" + name)
    print("PARTS")
    for part in root.findall(".//schematic/parts/part"):
        print(str(part.attrib))
    print("NETS")
    for net in root.findall(".//sheet/nets/net"):
        refs = [
            f"{pin.get('part')}.{pin.get('gate')}.{pin.get('pin')}"
            for pin in net.findall(".//pinref")
        ]
        print(net.get("name") + ": " + ", ".join(refs))
