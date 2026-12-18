test_that("a rejected input returns an error and a later call still runs", {
  err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
  expect_s3_class(err, "htconv_invalid_input")
  expect_s3_class(err, "htconv_error")
  expect_identical(err$name, "re")
  expect_identical(bitwAnd(err$status, 255L), 1L)
  expect_false(inherits(err, "try-error"))
  later <- colburn_nusselt(1e4, 0.7)
  expect_s3_class(later, "htconv_estimate")
  expect_true(is.finite(later$value))
  expect_gt(later$value, 0)

  none <- tryCatch(gnielinski_nusselt(1000, 0.7, 0.03), error = function(e) e)
  expect_s3_class(none, "htconv_no_value")

  bad_flow <- tryCatch(dittus_boelter_nusselt(1e4, 0.7, 2L), error = function(e) e)
  expect_s3_class(bad_flow, "htconv_invalid_input")
  expect_identical(bad_flow$name, "heat_flow")

  expect_true(nzchar(htconv_version()))
  expect_identical(error_kind(257L), 1L)
  expect_identical(error_kind_name(1L), "invalid_input")
})

test_that("the user page example matches a live call", {
  fd <- petukhov_friction_factor(1e4)
  nu <- gnielinski_nusselt(1e4, 0.7, fd$value)
  low <- colburn_nusselt(1e3, 0.7)
  err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
  ok <- colburn_nusselt(1e4, 0.7)
  lines <- c(
    sprintf("fd = %.6f", fd$value),
    sprintf("Nu = %.4f, out_of_range = %s", nu$value, if (is.null(nu$out_of_range)) "NULL" else nu$out_of_range),
    sprintf("Nu = %.4f, out_of_range = %s", low$value, if (is.null(low$out_of_range)) "NULL" else low$out_of_range),
    conditionMessage(err),
    sprintf("class = %s, status = %d, name = %s", class(err)[1], err$status, err$name),
    sprintf("later value = %.4f", ok$value)
  )
  page <- readLines(file.path(repo_root(), "r", "README.md"), warn = FALSE)
  for (line in lines) expect_true(any(page == line), info = line)
})
