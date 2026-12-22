package com.ricemath.htconv;

import java.nio.file.Files;
import java.nio.file.Path;
import java.lang.reflect.Method;
import java.util.regex.Pattern;

/** Plain Java acceptance tests, without a test framework. */
public final class BindingTest {
    private BindingTest() { }

    /** Runs header coverage before replay tests.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        var header = Files.readString(Path.of("capi/include/ricemath_htconv.h"));
        var functions = Pattern.compile("(?:int32_t|const char \\*) (rm_htconv_\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (functions.find()) {
            String c = functions.group(1).substring("rm_htconv_".length());
            boolean f32 = c.endsWith("_f32");
            String base = f32 ? c.substring(0, c.length() - 4) : c;
            String name = camel(base);
            Class<?>[] types = functions.group(2).equals("void") ? new Class<?>[0] :
                java.util.Arrays.stream(functions.group(2).split(", "))
                .filter(p -> !p.contains("*"))
                .map(p -> p.startsWith("double ") ? double.class : p.startsWith("float ") ? float.class : int.class)
                .toArray(Class<?>[]::new);
            // The integer-only f32 correction cannot be a return-type overload.
            if (f32 && base.equals("zukauskas_row_correction")) name += "F32";
            Method method = HtConv.class.getMethod(name, types);
            if (!java.lang.reflect.Modifier.isStatic(method.getModifiers())) throw new AssertionError(c);
            count++;
        }
        if (count < 3) throw new AssertionError("header parser found no API");
        System.out.println("Java header coverage: " + count + " functions");
    }

    static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }
}
