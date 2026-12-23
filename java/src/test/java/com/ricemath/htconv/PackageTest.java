package com.ricemath.htconv;

import java.nio.file.Files;
import java.nio.file.Path;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;

/** Offline Maven metadata acceptance checks. */
public final class PackageTest {
    private PackageTest() { }

    /** Validates the POM and Cargo version without Maven or downloads.
     * @param args unused
     * @throws Exception if metadata is missing or inconsistent
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        var pom = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile());
        var xpath = XPathFactory.newInstance().newXPath();
        for (String field : new String[]{"modelVersion", "groupId", "artifactId", "version", "name",
                "description", "url", "developers/developer/name", "scm/connection", "scm/developerConnection", "scm/url"}) {
            if (xpath.evaluate("/project/" + field, pom).isBlank()) throw new AssertionError("missing " + field);
        }
        if (!xpath.evaluate("/project/groupId", pom).equals("com.ricemath")
            || !xpath.evaluate("/project/artifactId", pom).equals("ricemath-ht-conv")
            || !xpath.evaluate("/project/url", pom).equals("https://ricemath.com")) throw new AssertionError("coordinates");
        var cargo = java.util.regex.Pattern.compile("(?m)^version = \"([^\"]+)\"")
            .matcher(Files.readString(Path.of("Cargo.toml")));
        if (!cargo.find() || !xpath.evaluate("/project/version", pom).equals(cargo.group(1)))
            throw new AssertionError("POM version differs from Cargo.toml");
        for (String license : new String[]{"MIT", "Apache-2.0"}) {
            if (!xpath.evaluate("/project/licenses/license[name='" + license + "']/url", pom).startsWith("https://"))
                throw new AssertionError("missing license " + license);
        }
        if (!xpath.evaluate("count(//dependency)", pom).equals("0")) throw new AssertionError("Java dependency");
        for (String plugin : new String[]{"maven-source-plugin", "maven-javadoc-plugin"}) {
            if (xpath.evaluate("/project/build/plugins/plugin[artifactId='" + plugin + "']/executions/execution/goals/goal", pom).isBlank())
                throw new AssertionError("missing attachment " + plugin);
        }
        System.out.println("Java Maven Central metadata and Cargo version: PASS");
    }
}
