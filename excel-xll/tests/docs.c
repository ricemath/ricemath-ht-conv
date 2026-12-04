/* Included by harness.c because the gate builds one translation unit. */
static int docs_example(HMODULE library, char output[4][256]) {
    static const struct {
        const char *procedure, *formula;
        double args[5];
        size_t count;
    } examples[] = {
        {"xll_colburn_nusselt", "HTCONV.COLBURN_NUSSELT(10000,0.7)", {10000, 0.7}, 2},
        {"xll_churchill_bernstein_cylinder_nusselt", "HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7)", {10000, 0.7}, 2},
        {"xll_hollands_horizontal_enclosure_nusselt", "HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(10000)", {10000}, 1},
        {"xll_colburn_nusselt", "HTCONV.COLBURN_NUSSELT(-1,0.7)", {-1, 0.7}, 2},
    };
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
        FARPROC address = GetProcAddress(library, examples[i].procedure);
        check(address != NULL, "document example export");
        if (address == NULL) { return 0; }
        const XLOPER12 *result = invoke(address, examples[i].args, examples[i].count);
        int valid = result != NULL && (i == 3
            ? result->xltype == xltypeErr && result->val.err == xlerrNum
            : result->xltype == xltypeNum);
        check(valid, "document example result type");
        if (!valid) { return 0; }
        if (i == 3) {
            (void)snprintf(output[i], 256, "%s = #NUM!", examples[i].formula);
        } else {
            (void)snprintf(output[i], 256, "%s = %.12g", examples[i].formula, result->val.num);
        }
        (void)puts(output[i]);
    }
    return 1;
}
static void docs_function(const char *line, unsigned seen[]) {
    if (strncmp(line, "| `HTCONV.", 10) != 0) { return; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char prefix[256], c_name[256];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", rows[i].name);
        if (strncmp(line, prefix, strlen(prefix)) != 0) { continue; }
        (void)snprintf(c_name, sizeof c_name, "`rm_htconv_%s`", rows[i].procedure + 4);
        check(strstr(line, c_name) != NULL, "document C function");
        check(rows[i].seen == 1, "document function registered");
        ++seen[i]; return;
    }
    (void)fprintf(stderr, "unknown document function: %s\n", line);
    check(0, "document function registered");
}
static void docs_difference(size_t index, const char *expected, const char *actual) {
    (void)fprintf(stderr, "document example line %u differs:\n  document: %s\n  harness:  %s\n",
                  (unsigned)(index + 1), expected, actual);
    check(0, "document example equality");
}
static void docs_check(HMODULE library) {
    char output[4][256] = {{0}};
    if (!docs_example(library, output)) { return; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    check(file != NULL, "docs/excel-xll.md required");
    if (file == NULL) { return; }
    unsigned seen[sizeof rows / sizeof rows[0]] = {0};
    char line[2048]; size_t index = 0;
    unsigned markers = 0; int waiting = 0, block = 0, closed = 0, differs = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        docs_function(line, seen);
        if (block) {
            if (strcmp(line, "```") == 0) { block = 0; closed = 1; continue; }
            const char *actual = index < 4 ? output[index] : "<end of example>";
            if (!differs && strcmp(line, actual) != 0) {
                docs_difference(index, line, actual); differs = 1;
            }
            ++index; continue;
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers; waiting = 1; continue;
        }
        if (waiting && strcmp(line, "```text") == 0) { waiting = 0; block = 1; }
        else if (waiting && line[0] != '\0') { check(0, "document example text fence"); waiting = 0; }
    }
    if (!differs && index < 4) { docs_difference(index, "<end of example>", output[index]); }
    check(markers == 1 && closed && !block && index == 4, "complete document example block");
    check(!ferror(file), "read XLL document"); check(fclose(file) == 0, "close XLL document");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "document function count %u: %s\n", seen[i], rows[i].name); }
        check(seen[i] == 1, "document names each registered function once");
    }
}
