package com.ricemath.htconv;

/** Isolated process for native loader checks. */
public final class LoaderProbe {
    private LoaderProbe() { }

    /** Prints the loaded version.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.println(HtConv.version());
    }
}
