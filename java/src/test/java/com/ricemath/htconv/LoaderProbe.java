package com.ricemath.htconv;

/** Isolated process for native loader checks. */
public final class LoaderProbe {
    private LoaderProbe() { }

    /** Prints the loaded version.
     * @param args unused
     * @throws Exception if extraction checks fail
     */
    public static void main(String[] args) throws Exception {
        System.out.println(HtConv.version());
        if (Boolean.getBoolean("ricemath.loader.check-temp")) {
            try (var files = java.nio.file.Files.list(java.nio.file.Path.of(System.getProperty("java.io.tmpdir")))) {
                var directories = files.toList();
                if (directories.size() != 1) throw new AssertionError("expected one private extraction folder");
                var directory = directories.getFirst();
                if (!java.nio.file.Files.isRegularFile(directory.resolve(System.mapLibraryName("ricemath_ht_conv_capi"))))
                    throw new AssertionError("missing extracted library");
                if (directory.getFileSystem().supportedFileAttributeViews().contains("posix")) {
                    var permissions = java.nio.file.Files.getPosixFilePermissions(directory);
                    if (permissions.stream().anyMatch(p -> !p.name().startsWith("OWNER_")))
                        throw new AssertionError("extraction folder is not private");
                }
            }
        }
    }
}
