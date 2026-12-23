package com.ricemath.descriptivestats;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.Node;

/** Checks that pom.xml is well formed, has the fields that Maven Central requires and the Cargo.toml version. */
public final class PomCheck {
    private PomCheck() { }

    private static void check(boolean ok, String what) {
        if (!ok) { throw new AssertionError("pom.xml: " + what); }
    }

    private static Element child(Element parent, String name) {
        for (Node n = parent.getFirstChild(); n != null; n = n.getNextSibling()) {
            if (n instanceof Element e && e.getTagName().equals(name)) { return e; }
        }
        return null;
    }

    private static String text(Element root, String... path) {
        Element e = root;
        for (String name : path) {
            e = e == null ? null : child(e, name);
        }
        return e == null ? "" : e.getTextContent().trim();
    }

    /** Run the checks.
     * @param args path of pom.xml and path of Cargo.toml
     * @throws Exception when a file cannot be read or parsed
     */
    public static void main(String[] args) throws Exception {
        Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(args[0]);
        Element root = doc.getDocumentElement();
        String[][] required = {{"groupId"}, {"artifactId"}, {"version"}, {"name"}, {"description"}, {"url"},
            {"licenses", "license", "name"}, {"developers", "developer", "name"}, {"scm", "url"}};
        for (String[] path : required) {
            check(!text(root, path).isEmpty(), "lacks " + String.join("/", path));
        }
        check(text(root, "groupId").equals("com.ricemath"), "groupId");
        check(text(root, "artifactId").equals("ricemath-descriptive-stats"), "artifactId");
        check(root.getElementsByTagName("license").getLength() == 2, "needs both licences");
        check(child(root, "dependencies") == null, "must have no dependency");
        Matcher m = Pattern.compile("^version = \"([^\"]*)\"", Pattern.MULTILINE)
            .matcher(Files.readString(Path.of(args[1])));
        check(m.find() && m.group(1).equals(text(root, "version")), "version differs from Cargo.toml");
        System.out.println("pom.xml: ok");
    }
}
