test_that("Given phase references, when the zero argument constant is called, then every reference bound holds", {
  path <- file.path(repo_root(), "tests", "data", "phase_change", "phase_change.tsv")
  rows <- read.delim(path, comment.char = "#", check.names = FALSE)
  rows <- rows[rows[["function"]] == "zuber_large_plate_constant", ]
  expect_gt(nrow(rows), 0L)
  value <- zuber_large_plate_constant()
  expect_type(value, "double")
  expect_length(value, 1L)
  for (i in seq_len(nrow(rows))) {
    expect_lte(abs(value - rows$o[[i]]), rows$k[[i]] * 2^-52 * abs(rows$o[[i]]))
  }
  expect_identical(zuber_large_plate_constant(), value)
  expect_error(zuber_large_plate_constant(1), "unused argument")
})
