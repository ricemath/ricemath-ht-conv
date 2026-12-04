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
        char prefix[256]; char c_name[256];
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
struct DocsBlock {
    size_t index;
    unsigned markers;
    int waiting, block, closed, differs;
};
static void docs_line(const char *line, char output[4][256], struct DocsBlock *state) {
    if (state->block) {
        if (strcmp(line, "```") == 0) { state->block = 0; state->closed = 1; return; }
        const char *actual = state->index < 4 ? output[state->index] : "<end of example>";
        if (!state->differs && strcmp(line, actual) != 0) {
            docs_difference(state->index, line, actual); state->differs = 1;
        }
        ++state->index; return;
    }
    if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
        ++state->markers; state->waiting = 1; return;
    }
    if (state->waiting && line[0] != '\0') {
        check(strcmp(line, "```text") == 0, "document example text fence");
        state->block = strcmp(line, "```text") == 0; state->waiting = 0;
    }
}
static void docs_check(HMODULE library) {
    char output[4][256] = {{0}};
    if (!docs_example(library, output)) { return; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    check(file != NULL, "docs/excel-xll.md required");
    if (file == NULL) { return; }
    unsigned seen[sizeof rows / sizeof rows[0]] = {0};
    char line[2048]; struct DocsBlock state = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        docs_function(line, seen); docs_line(line, output, &state);
    }
    if (!state.differs && state.index < 4) { docs_difference(state.index, "<end of example>", output[state.index]); }
    check(state.markers == 1 && state.closed && !state.block && state.index == 4, "complete document example block");
    check(!ferror(file), "read XLL document"); check(fclose(file) == 0, "close XLL document");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "document function count %u: %s\n", seen[i], rows[i].name); }
        check(seen[i] == 1, "document names each registered function once");
    }
}
