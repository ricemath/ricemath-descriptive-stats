"""Gate check of java/pom.xml (standard library only): well formed, fields that Maven Central requires,
no dependency, and the version of Cargo.toml."""
import re
import sys
import xml.etree.ElementTree as ET

NS = {"m": "http://maven.apache.org/POM/4.0.0"}


def main(pom, cargo):
    root = ET.parse(pom).getroot()

    def text(path):
        node = root.find(path, NS)
        return (node.text or "").strip() if node is not None else ""

    for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
                 "m:licenses/m:license/m:name", "m:developers/m:developer/m:name", "m:scm/m:url"):
        if not text(path):
            sys.exit("pom.xml lacks " + path)
    if text("m:groupId") != "com.ricemath" or text("m:artifactId") != "ricemath-descriptive-stats":
        sys.exit("pom.xml coordinates are wrong")
    if len(root.findall("m:licenses/m:license", NS)) != 2:
        sys.exit("pom.xml needs both licences")
    if root.find("m:dependencies", NS) is not None:
        sys.exit("pom.xml must have no dependency")
    with open(cargo, encoding="utf-8") as handle:
        found = re.search(r'^version = "([^"]*)"', handle.read(), re.MULTILINE)
    if not found or found.group(1) != text("m:version"):
        sys.exit("pom.xml version differs from Cargo.toml")
    print("pom.xml: ok")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
