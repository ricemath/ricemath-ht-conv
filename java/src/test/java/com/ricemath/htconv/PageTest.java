package com.ricemath.htconv;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Executes the published example and tests the documented loader choices. */
public final class PageTest {
    private PageTest() { }

    /** Checks the user page and loading in fresh Java processes.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var example = Pattern.compile("```java\\n(.*?)\\n```", Pattern.DOTALL).matcher(page);
        if (!example.find()) throw new AssertionError("no complete Java example");
        Path output = Path.of("target/java-example");
        Files.createDirectories(output);
        Path source = output.resolve("Example.java");
        Files.writeString(source, example.group(1));
        String classes = Path.of("target/java").toAbsolutePath().toString();
        int status = ToolProvider.getSystemJavaCompiler().run(null, null, null,
            "--release", "22", "-Xlint:all", "-Werror", "-cp", classes, "-d", output.toString(), source.toString());
        if (status != 0) throw new AssertionError("example does not compile");
        String nativeFile = Path.of(System.getProperty("ricemath.ht-conv.lib")).toAbsolutePath().toString();
        String result = run(classes + java.io.File.pathSeparator + output.toAbsolutePath(),
            List.of("-Dricemath.ht-conv.lib=" + nativeFile), null, "Example", true);
        var expected = Pattern.compile("Output:\\n\\n```text\\n(.*?)\\n```", Pattern.DOTALL).matcher(page);
        if (!expected.find() || !result.strip().equals(expected.group(1).strip()))
            throw new AssertionError("documented output differs: " + result);
        for (var method : HtConv.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers()) && !page.contains(method.getName()))
                throw new AssertionError("undocumented method: " + method.getName());
        }
        String probe = "com.ricemath.htconv.LoaderProbe";
        String version = HtConv.version();
        checkVersion(run(classes, List.of("-Dricemath.ht-conv.lib=" + nativeFile), "/missing/library", probe, true), version);
        checkVersion(run(classes, List.of("-Dricemath.ht-conv.lib=/missing/library"), nativeFile, probe, true), version);
        checkVersion(run(classes, List.of("-Djava.library.path=" + Path.of(nativeFile).getParent()), null, probe, true), version);
        Path jar = Path.of("target/java-loader-test.jar");
        try (var archive = new JarOutputStream(Files.newOutputStream(jar)); var files = Files.walk(Path.of(classes))) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                archive.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace(java.io.File.separatorChar, '/')));
                Files.copy(file, archive);
                archive.closeEntry();
            }
            archive.putNextEntry(new JarEntry("native/" + platform() + "/" + System.mapLibraryName("ricemath_ht_conv_capi")));
            Files.copy(Path.of(nativeFile), archive);
            archive.closeEntry();
        }
        Path temporary = Path.of("target/java-loader-temp").toAbsolutePath();
        Files.createDirectories(temporary);
        checkVersion(run(jar.toAbsolutePath().toString(), List.of("-Djava.library.path=/missing",
            "-Djava.io.tmpdir=" + temporary, "-Dricemath.loader.check-temp=true"), null, probe, true), version);
        try (var files = Files.list(temporary)) {
            if (files.findAny().isPresent()) throw new AssertionError("extracted library was not cleaned up");
        }
        String unsupported = run(jar.toAbsolutePath().toString(),
            List.of("-Dos.arch=unsupported-cpu", "-Djava.library.path=/missing"), null, probe, false);
        if (!unsupported.contains("unsupported-cpu") || !unsupported.contains("ricemath.ht-conv.lib"))
            throw new AssertionError("unsupported platform diagnostic: " + unsupported);
        String missing = run(classes, List.of("-Dricemath.ht-conv.lib=/missing/library", "-Djava.library.path=/missing"), null, probe, false);
        if (!missing.contains("ricemath.ht-conv.lib") || !missing.contains(System.mapLibraryName("ricemath_ht_conv_capi")))
            throw new AssertionError("loader error lacks instructions: " + missing);
        System.out.println("Java page example, function documentation and loader routes: PASS");
    }

    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch");
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        return os + "-" + arch;
    }

    private static void checkVersion(String output, String expected) {
        if (!output.strip().equals(expected)) throw new AssertionError(output);
    }

    private static String run(String classPath, List<String> options, String environment,
                              String main, boolean success) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(options);
        command.addAll(List.of("-cp", classPath, main));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_HT_CONV_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("DYLD_LIBRARY_PATH");
        builder.environment().remove("JAVA_TOOL_OPTIONS");
        builder.environment().remove("JDK_JAVA_OPTIONS");
        if (environment != null) builder.environment().put("RICEMATH_HT_CONV_LIB", environment);
        var process = builder.start();
        if (!process.waitFor(8, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("Java subprocess exceeded eight seconds");
        }
        String text = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8)
            .replace("\r\n", "\n");
        if ((process.exitValue() == 0) != success) throw new AssertionError(text);
        return text;
    }
}
