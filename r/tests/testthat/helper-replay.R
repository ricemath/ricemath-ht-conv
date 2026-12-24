# Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

repo_root <- function() {
  env <- Sys.getenv("RICEMATH_HT_CONV_ROOT", "")
  if (nzchar(env) && dir.exists(file.path(env, "tests", "fixtures"))) {
    return(normalizePath(env, mustWork = TRUE))
  }
  for (up in 2:6) {
    cand <- normalizePath(file.path(getwd(), paste(rep("..", up), collapse = .Platform$file.sep)), mustWork = FALSE)
    if (dir.exists(file.path(cand, "tests", "fixtures"))) return(cand)
  }
  stop("Set RICEMATH_HT_CONV_ROOT to the repository root.", call. = FALSE)
}

read_table <- function(path) {
  lines <- readLines(path, warn = FALSE, encoding = "UTF-8")
  comment_header <- NULL
  for (line in lines) {
    if (!startsWith(line, "#")) next
    body <- sub("^columns:\\s*", "", sub(";.*$", "", sub("^#+\\s*", "", line)))
    parts <- strsplit(trimws(body), "[[:space:]]+")[[1]]
    if (length(parts) >= 4L && parts[[1]] == "function" && ("o" %in% parts || "error" %in% parts)) {
      comment_header <- parts
      break
    }
  }
  data_lines <- lines[!startsWith(lines, "#") & nzchar(trimws(lines))]
  rows <- strsplit(data_lines, "\t", fixed = TRUE)
  header <- NULL
  if (length(rows) && length(rows[[1]]) > 1L && rows[[1]][[1]] == "function") {
    header <- rows[[1]]
    rows <- rows[-1]
  } else if (!is.null(comment_header)) {
    header <- comment_header
  }
  list(header = header, rows = rows)
}

field_of <- function(values, name) {
  raw <- values[[name]]
  if (is.null(raw)) NA_character_ else trimws(raw)
}

row_values <- function(header, fields) {
  if (length(fields) < length(header)) {
    fields <- c(fields, rep("", length(header) - length(fields)))
  }
  stats::setNames(as.list(fields[seq_along(header)]), header)
}

build_args <- function(name, values) {
  spec <- get(".htconv_signature", envir = asNamespace("ricemath.htconv"))[[name]]
  if (is.null(spec)) stop(sprintf("no signature for %s", name), call. = FALSE)
  numeric_i <- 0L
  args <- vector("list", length(spec$names))
  names(args) <- spec$names
  for (i in seq_along(spec$names)) {
    arg <- spec$names[[i]]
    kind <- spec$kinds[[i]]
    if (kind == "heat_flow") {
      args[[i]] <- field_of(values, "variant")
    } else if (kind == "layout") {
      variant <- field_of(values, "variant")
      if (is.na(variant) || !nzchar(variant) || variant == "-") variant <- field_of(values, "layout")
      args[[i]] <- sub("/.*$", "", variant)
    } else if (kind == "rows") {
      variant <- field_of(values, "variant")
      if (!is.na(variant) && grepl("/", variant)) {
        args[[i]] <- as.numeric(sub("^.*/", "", variant))
      } else {
        raw <- field_of(values, "rows")
        if (is.na(raw) || raw == "-") raw <- field_of(values, "a2")
        args[[i]] <- as.numeric(raw)
      }
    } else if (kind == "assisting") {
      args[[i]] <- field_of(values, "variant")
    } else {
      raw <- if (arg %in% names(values)) field_of(values, arg) else NA_character_
      if (is.na(raw) || !nzchar(raw) || raw == "-") {
        numeric_i <- numeric_i + 1L
        raw <- field_of(values, paste0("a", numeric_i))
      }
      if (is.na(raw) || !nzchar(raw) || raw == "-") {
        stop(sprintf("missing %s for %s", arg, name), call. = FALSE)
      }
      args[[i]] <- as.numeric(raw)
    }
  }
  args
}

classify_row <- function(values) {
  invalid <- field_of(values, "invalid_name")
  if (!is.na(invalid) && nzchar(invalid) && invalid != "-") {
    return(list(kind = "invalid", name = invalid))
  }
  err <- field_of(values, "error")
  if (is.na(err) || !nzchar(err) || err == "-") return(list(kind = "value", name = NA_character_))
  folded <- gsub("_", "", tolower(err), fixed = TRUE)
  if (folded == "novalue") return(list(kind = "novalue", name = NA_character_))
  if (startsWith(folded, "invalidinput:")) {
    return(list(kind = "invalid", name = sub("^[^:]*:", "", err)))
  }
  if (folded == "invalidinput") return(list(kind = "invalid", name = NA_character_))
  if (grepl("^[A-Za-z_][A-Za-z0-9_]*$", err)) return(list(kind = "invalid", name = err))
  stop(sprintf("unknown error mark %s", err), call. = FALSE)
}

limit_of <- function(values, f32) {
  o <- as.numeric(field_of(values, "o"))
  k_raw <- field_of(values, "k")
  bound <- field_of(values, "bound")
  eps <- if (f32) 2^-23 else 2^-52
  if (!is.na(k_raw) && nzchar(k_raw) && k_raw != "-") {
    scale_raw <- field_of(values, "scale")
    scale <- if (!is.na(scale_raw) && nzchar(scale_raw) && scale_raw != "-") as.numeric(scale_raw) else abs(o)
    as.numeric(k_raw) * eps * scale
  } else if (!is.na(bound) && nzchar(bound) && bound != "-") {
    as.numeric(bound)
  } else {
    16 * eps * abs(o)
  }
}

range_ok <- function(got, want) {
  known <- c("re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz")
  if (is.na(want) || !nzchar(want) || want %in% c("-", "in")) return(is.null(got))
  if (identical(got, want)) return(TRUE)
  identical(got, "other") && !(want %in% known)
}

replay_file <- function(path, f32, box) {
  table <- read_table(path)
  if (is.null(table$header)) stop(sprintf("no columns in %s", path), call. = FALSE)
  ns <- asNamespace("ricemath.htconv")
  for (i in seq_along(table$rows)) {
    fields <- table$rows[[i]]
    if (!length(fields) || !nzchar(fields[[1]]) || fields[[1]] == "function") next
    values <- row_values(table$header, fields)
    name <- values[["function"]]
    if (is.null(name) || !nzchar(name)) name <- fields[[1]]
    where <- sprintf("%s:%d %s", path, i, name)
    result <- tryCatch({
      args <- build_args(name, values)
      fn_name <- if (f32) paste0(name, "_f32") else name
      fn <- get(fn_name, envir = ns, mode = "function")
      do.call(fn, args)
    }, error = function(e) e)
    mark <- classify_row(values)
    box$n <- box$n + 1L
    bad <- NULL
    if (mark$kind == "value" && inherits(result, "htconv_no_value") &&
        identical(as.numeric(field_of(values, "o")), 0)) {
      # An oracle value of 0 is outside the Estimate contract (value > 0): NoValue is the answer.
      bad <- NULL
    } else if (mark$kind == "value") {
      if (!inherits(result, "htconv_estimate")) {
        bad <- sprintf("%s expected a value, got %s", where, if (inherits(result, "condition")) conditionMessage(result) else "non-estimate")
      } else {
        limit <- limit_of(values, f32)
        gap <- abs(result$value - as.numeric(field_of(values, "o")))
        if (!is.finite(gap) || gap > limit) bad <- sprintf("%s value gap %g > %g", where, gap, limit)
        else if (!range_ok(result$out_of_range, field_of(values, "range"))) {
          bad <- sprintf("%s range %s != %s", where, deparse(result$out_of_range), field_of(values, "range"))
        }
      }
    } else if (!inherits(result, "htconv_error")) {
      bad <- sprintf("%s expected an error (%s)", where, mark$kind)
    } else if (mark$kind == "invalid" && (!inherits(result, "htconv_invalid_input") || (!is.na(mark$name) && !identical(result$name, mark$name)))) {
      bad <- sprintf("%s invalid name %s != %s", where, result$name, mark$name)
    } else if (mark$kind == "novalue" && !inherits(result, "htconv_no_value")) {
      bad <- sprintf("%s expected no_value, got %s", where, class(result)[1])
    }
    if (!is.null(bad)) {
      box$failures <- c(box$failures, bad)
      if (length(box$failures) >= 12L) return(invisible(FALSE))
    }
  }
  invisible(TRUE)
}
