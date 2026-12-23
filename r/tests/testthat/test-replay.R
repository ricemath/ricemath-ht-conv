test_that("every header function is exported", {
  sig <- get(".htconv_signature", envir = asNamespace("ricemath.htconv"))
  ns <- asNamespace("ricemath.htconv")
  expect_gte(length(sig), 50)
  for (name in names(sig)) {
    expect_true(exists(name, envir = ns, mode = "function", inherits = FALSE), info = name)
    expect_true(exists(paste0(name, "_f32"), envir = ns, mode = "function", inherits = FALSE), info = name)
  }
})

test_that("each header function agrees with the repository cases", {
  root <- repo_root()
  files <- c(
    file.path(root, "tests", "fixtures", "values.tsv"),
    file.path(root, "tests", "fixtures", "values_f32.tsv"),
    setdiff(
      list.files(file.path(root, "tests", "data"), pattern = "\\.tsv$", full.names = TRUE),
      file.path(root, "tests", "data", "uncertain_reference.tsv")
    )
  )
  box <- new.env(parent = emptyenv())
  box$failures <- character()
  box$n <- 0L
  for (path in files) {
    f32 <- grepl("_f32\\.tsv$", path)
    replay_file(path, f32, box)
    if (length(box$failures) >= 12L) break
  }
  expect_gt(box$n, 8000)
  if (length(box$failures)) {
    stop(paste(box$failures, collapse = "\n"), call. = FALSE)
  }
  expect_identical(box$failures, character())
})
