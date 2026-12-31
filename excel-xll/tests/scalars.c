/* Included by harness.c to test the registered zero argument functions. */
static void scalar_replay(HMODULE library) {
    FARPROC address = GetProcAddress(library, "xll_version");
    check(address != NULL, "Given the XLL, when version is requested, then its export exists");
    if (address != NULL) {
        const char *expected = rm_htconv_version();
        check(expected != NULL && expected[0] != '\0', "C version is nonempty");
        check(equal(invoke(address, NULL, 0, 0), expected), "version equals the C version");
        check(equal(invoke(address, NULL, 0, 0), expected), "version can be called repeatedly");
    }
    address = GetProcAddress(library, "xll_zuber_large_plate_constant");
    check(address != NULL, "Given phase references, when the constant is called, then its export exists");
    if (address == NULL) { return; }
    FILE *file = fopen("tests/data/phase_change/phase_change.tsv", "r");
    check(file != NULL, "phase reference table exists");
    if (file == NULL) { return; }
    char line[2048]; unsigned seen = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "zuber_large_plate_constant\t", 26) != 0) { continue; }
        char *context = NULL;
        const char *field = strtok_s(line, "\t", &context);
        for (size_t i = 0; i < 12 && field != NULL; ++i) { field = strtok_s(NULL, "\t", &context); }
        check(field != NULL, "constant reference value exists");
        if (field == NULL) { continue; }
        double expected = strtod(field, NULL);
        field = strtok_s(NULL, "\t\r\n", &context);
        check(field != NULL, "constant reference tolerance exists");
        if (field == NULL) { continue; }
        double bound = strtod(field, NULL) * DBL_EPSILON * fabs(expected);
        const XLOPER12 *result = invoke(address, NULL, 0, 0);
        check(result != NULL && result->xltype == xltypeNum, "constant returns a number");
        if (result != NULL && result->xltype == xltypeNum) {
            check(fabs(result->val.num - expected) <= bound, "constant meets the reference bound");
        }
        ++seen;
    }
    check(!ferror(file), "read phase references");
    check(fclose(file) == 0, "close phase references");
    check(seen > 0, "constant references were replayed");
}
