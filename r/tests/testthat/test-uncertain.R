# Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
#
# Uncertain S3 inputs for the R functions. The test double below is offline: a value and
# coefficients on independent unit-variance atoms. The package sees only its class name,
# nominal(), std_dev(), covariance() and the operators.

meas <- function(nominal, sd, atom = paste0("a", format(runif(1), digits = 15)), cov = TRUE) {
  structure(
    list(v = nominal, a = stats::setNames(sd, atom), bad = if (!is.finite(sd) || sd < 0) sd),
    class = if (cov) "tmeas" else "tnc"
  )
}
nominal <- function(x) UseMethod("nominal")
std_dev <- function(x) UseMethod("std_dev")
covariance <- function(x, y) UseMethod("covariance")
nominal.tmeas <- function(x) x$v
std_dev.tmeas <- function(x) if (!is.null(x$bad)) x$bad else sqrt(sum(x$a^2))
nominal.tnc <- nominal.tmeas
std_dev.tnc <- std_dev.tmeas
covariance.tmeas <- function(x, y) {
  common <- intersect(names(x$a), names(y$a))
  sum(x$a[common] * y$a[common])
}
Ops.tmeas <- function(e1, e2) {
  one <- if (inherits(e1, c("tmeas", "tnc"))) e1 else NULL
  two <- if (inherits(e2, c("tmeas", "tnc"))) e2 else NULL
  cls <- class(if (is.null(one)) two else one)
  parts <- function(z) if (inherits(z, c("tmeas", "tnc"))) z else list(v = z, a = numeric())
  p <- parts(e1)
  q <- parts(e2)
  names_all <- union(names(p$a), names(q$a))
  pa <- stats::setNames(numeric(length(names_all)), names_all)
  qa <- pa
  pa[names(p$a)] <- p$a
  qa[names(q$a)] <- q$a
  switch(
    .Generic,
    "+" = structure(list(v = p$v + q$v, a = pa + qa), class = cls),
    "-" = structure(list(v = p$v - q$v, a = pa - qa), class = cls),
    "*" = if (length(p$a) && length(q$a)) {
      stop("product of two measured values is not part of this double")
    } else {
      structure(list(v = p$v * q$v, a = pa * q$v + qa * p$v), class = cls)
    },
    stop("operator not supported")
  )
}
Ops.tnc <- Ops.tmeas

reference <- function() {
  lines <- readLines(file.path(repo_root(), "tests", "data", "uncertain_reference.tsv"))
  fields <- strsplit(lines[-(1:2)], "\t", fixed = TRUE)
  lapply(fields, function(f) {
    list(
      name = f[[1]],
      x = as.numeric(strsplit(f[[2]], ",", fixed = TRUE)[[1]]),
      value = as.numeric(f[[3]]),
      gradient = as.numeric(strsplit(f[[4]], ",", fixed = TRUE)[[1]])
    )
  })
}

quiet <- function(expr) {
  withCallingHandlers(expr, htconv_near_limit = function(w) invokeRestart("muffleWarning"))
}

# The argument list of a table row: real inputs in the order of the signature, the fixed
# choice (after the colon in the row name) in its place.
row_args <- function(row, wrap) {
  parts <- strsplit(row$name, ":", fixed = TRUE)[[1]]
  sig <- ricemath.htconv:::.htconv_signature[[parts[[1]]]]
  args <- vector("list", length(sig$kinds))
  k <- 0L
  for (i in seq_along(sig$kinds)) {
    if (sig$kinds[[i]] == "number") {
      k <- k + 1L
      args[[i]] <- wrap(k, row$x[[k]])
    } else {
      args[[i]] <- parts[[2]]
    }
  }
  list(fn = get(parts[[1]], envir = asNamespace("ricemath.htconv")), args = args)
}

test_that("plain calls are unchanged", {
  expect_identical(class(colburn_nusselt(1e4, 0.7)), "htconv_estimate")
  expect_identical(names(colburn_nusselt(1e4, 0.7)), c("value", "out_of_range"))
  expect_identical(colburn_nusselt(1e4L, 0.7)$value, colburn_nusselt(1e4, 0.7)$value)
  expect_error(colburn_nusselt("a", 0.7), "argument 1 must be one number")
  expect_error(colburn_nusselt(c(1e4, 2e4), 0.7), "argument 1 must be one number")
  expect_error(colburn_nusselt(-1, 0.7), class = "htconv_invalid_input")
  expect_identical(names(formals(colburn_nusselt)), c("re", "pr"))
  expect_false("nominal" %in% strsplit(
    readLines(file.path(repo_root(), "r", "DESCRIPTION")), " ", fixed = TRUE
  )[[1]])
})

test_that("measured inputs give the plain nominal bits and the reference deviation", {
  rows <- reference()
  expect_gte(length(rows), 100L)
  for (row in rows) {
    # every input measured, 1e-4 relative deviation
    all_m <- row_args(row, function(k, x) meas(x, abs(x) * 1e-4, paste0("k", k)))
    plain <- row_args(row, function(k, x) x)
    got <- quiet(do.call(all_m$fn, all_m$args))
    want <- do.call(plain$fn, plain$args)
    expect_identical(nominal(got$value), want$value, info = row$name)
    s <- abs(row$x) * 1e-4
    expect_equal(std_dev(got$value), sqrt(sum((row$gradient * s)^2)), tolerance = 1e-8,
                 info = row$name)
    # the first input measured and exact, the others plain numbers
    mixed <- row_args(row, function(k, x) if (k == 1L) meas(x, 0, "z") else x)
    one <- quiet(do.call(mixed$fn, mixed$args))
    expect_identical(nominal(one$value), want$value, info = row$name)
    expect_identical(std_dev(one$value), 0, info = row$name)
  }
})

test_that("correlation survives composition", {
  x <- meas(5000, 50, "u")
  y <- meas(0.7, 0.07, "u")
  g <- c(0.0039032356433374072, 20.826206733511666)
  corr <- churchill_bernstein_cylinder_nusselt(x, y)
  want <- sqrt((g[[1]] * 50 + g[[2]] * 0.07)^2)
  expect_equal(std_dev(corr$value), want, tolerance = 1e-9)
  indep <- churchill_bernstein_cylinder_nusselt(
    meas(5000, 50, "u1", cov = FALSE), meas(0.7, 0.07, "u2", cov = FALSE)
  )
  expect_equal(std_dev(indep$value), sqrt((g[[1]] * 50)^2 + (g[[2]] * 0.07)^2), tolerance = 1e-9)
  shared <- meas(3e4, 100, "s")
  first <- colburn_nusselt(shared, 0.7)
  second <- colburn_nusselt(shared, 0.7)
  expect_identical(std_dev(first$value - second$value), 0)
  expect_identical(nominal(first$value - second$value), 0)
  other <- colburn_nusselt(meas(4e4, 100, "s"), 0.7)
  expect_gt(std_dev(first$value - other$value), 0)
})

test_that("invalid inputs and propagation errors are clear", {
  for (bad in list(-1, Inf, NaN)) {
    err <- tryCatch(colburn_nusselt(meas(1e4, bad, "b"), 0.7), error = function(e) e)
    expect_s3_class(err, "htconv_invalid_input")
    expect_identical(err$name, "std_dev")
    expect_match(conditionMessage(err), "std_dev")
  }
  err <- tryCatch(colburn_nusselt(meas("x", 1, "b"), 0.7), error = function(e) e)
  expect_s3_class(err, "htconv_type_error")
  expect_match(conditionMessage(err), "nominal")
  err <- tryCatch(colburn_nusselt(meas(-5, 0.1, "b"), 0.7), error = function(e) e)
  expect_s3_class(err, "htconv_error")
  expect_true(nzchar(err$name))
  err <- tryCatch(colburn_nusselt(list(meas(1e4, 1, "p"), meas(2e4, 1, "q")), 0.7),
                  error = function(e) e)
  expect_s3_class(err, "htconv_type_error")
  expect_match(conditionMessage(err), "batch arrays")
  err <- tryCatch(rectangular_hydraulic_diameter(meas(-1, 0.1, "w"), 2), error = function(e) e)
  expect_s3_class(err, "htconv_invalid_input")
  expect_true(nzchar(err$name))
})

test_that("near limits warn with a distinct class and return the full result", {
  x <- meas(3.0001e5, 100, "n")
  got <- NULL
  w <- tryCatch(
    withCallingHandlers(
      {
        got <- globe_dropkin_horizontal_enclosure_nusselt(x, 0.7)
        NULL
      },
      htconv_near_limit = function(w) {
        stop(w)
      }
    ),
    htconv_near_limit = function(w) w
  )
  expect_s3_class(w, "htconv_near_limit")
  expect_s3_class(w, "warning")
  expect_identical(w$input, "ra")
  expect_match(conditionMessage(w), "ra")
  expect_warning(
    full <- globe_dropkin_horizontal_enclosure_nusselt(x, 0.7),
    class = "htconv_near_limit"
  )
  expect_s3_class(full, "htconv_estimate")
  expect_gt(std_dev(full$value), 0)
})

test_that("a jump makes the only output unavailable", {
  err <- tryCatch(horizontal_plate_upper_hot_nusselt(meas(1e7, 1e5, "j")), error = function(e) e)
  expect_s3_class(err, "htconv_no_value")
  expect_s3_class(err, "htconv_error")
  ok <- horizontal_plate_upper_hot_nusselt(meas(2e7, 1e4, "j"))
  expect_identical(length(ok$unavailable), 0L)
})
