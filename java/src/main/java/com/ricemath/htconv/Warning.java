package com.ricemath.htconv;

/**
 * A warning of an uncertain result.
 *
 * @param kind the warning kind, for example near_limit
 * @param input the name of the affected input
 */
public record Warning(String kind, String input) {
    @Override
    public String toString() {
        return kind + ": " + input;
    }
}
